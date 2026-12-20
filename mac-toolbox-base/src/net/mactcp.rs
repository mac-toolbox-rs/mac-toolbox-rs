//! MacTCP: TCP and UDP through the `.IPP` driver, and the name resolver.
//!
//! This is the older of the Mac's two TCP/IP interfaces. It is the only one
//! on a Mac that runs MacTCP (System 6 and 7), and Open Transport keeps it
//! working (its `.IPP` driver and resolver stand in for MacTCP's), so a
//! program that uses it runs on every Mac with TCP/IP, 68k or PowerPC.
//! [`super::OpenTransport`] is the newer interface.
//!
//! Every call here waits for the driver to finish, giving time to other
//! programs while it waits. The driver's own time limits end a call that
//! gets no answer, so each call takes a time limit in seconds.
//!
//! ```rust,ignore
//! let ip = MacTcp::open()?;
//! let mut stream = ip.tcp_connect(SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 7007), 20)?;
//! stream.send(b"hello\n", 20)?;
//! let n = stream.recv(&mut buf, 20)?;
//! ```
//!
//! Errors are the driver's result codes (`OSErr`): `-23015` open failed,
//! `-23016` time limit, `-23012` connection ended, and so on.

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{addr_of, addr_of_mut, null_mut, read_volatile};

use super::types::{Ipv4Addr, SocketAddrV4};
use crate::sys;

/// The result of a MacTCP call: the value, or the driver's result code.
pub type MacTcpResult<T> = Result<T, i16>;

// The driver's control codes.
const IPCTL_GET_ADDR: i16 = 15;
const UDP_CREATE: i16 = 20;
const UDP_READ: i16 = 21;
const UDP_BFR_RETURN: i16 = 22;
const UDP_WRITE: i16 = 23;
const UDP_RELEASE: i16 = 24;
const TCP_CREATE: i16 = 30;
const TCP_ACTIVE_OPEN: i16 = 32;
const TCP_SEND: i16 = 34;
const TCP_RCV: i16 = 37;
const TCP_CLOSE: i16 = 38;
const TCP_RELEASE: i16 = 42;

/// The connection is closing: the other side has sent all its data.
pub const CONNECTION_CLOSING: i16 = -23005;
/// The time limit of a call passed.
pub const COMMAND_TIMEOUT: i16 = -23016;
/// The resolver is still looking the name up.
const CACHE_FAULT: i32 = -23042;
/// Not enough memory for a stream's buffers.
const MEM_FULL_ERR: i16 = -108;

/// `ulpTimeoutValue` and `ulpTimeoutAction` hold values: bits 7 and 6.
const TIMEOUT_VALID: u8 = 0xC0;
/// End the connection when the time limit passes.
const TIMEOUT_ABORT: u8 = 1;

const TCP_BUFFER: u32 = 16384;
const UDP_BUFFER: u32 = 8192;

/// Let other programs run, and the driver with them.
fn give_time() {
    let mut event: sys::EventRecord = unsafe { core::mem::zeroed() };
    unsafe { sys::EventAvail(0, &mut event) };
}

/// A block that does not move, zeroed. The driver keeps the address of a
/// parameter block and of a stream's buffer while it works.
fn new_block(size: usize) -> MacTcpResult<*mut u8> {
    let p = crate::mem::program_alloc(core::ptr::null_mut(), || unsafe { sys::NewPtrClear(size as sys::Size) }) as *mut u8;
    if p.is_null() {
        Err(MEM_FULL_ERR)
    } else {
        Ok(p)
    }
}

// A stream that is still open when the program ends keeps receiving into
// memory that is no longer the program's, which stops the whole Mac. So the
// streams that exist are listed here, and released if the program ends
// without dropping them (a panic, exit_to_shell).
const MAX_LIVE: usize = 16;
#[derive(Clone, Copy)]
struct Live {
    stream: sys::StreamPtr,
    refnum: i16,
    release: i16,
}
static mut LIVE: [Option<Live>; MAX_LIVE] = [None; MAX_LIVE];

fn track(stream: sys::StreamPtr, refnum: i16, release: i16) {
    unsafe {
        let live = &mut *(&raw mut LIVE);
        if let Some(free) = live.iter_mut().find(|l| l.is_none()) {
            *free = Some(Live { stream, refnum, release });
        }
    }
}

fn untrack(stream: sys::StreamPtr) {
    unsafe {
        let live = &mut *(&raw mut LIVE);
        for l in live.iter_mut() {
            if matches!(l, Some(x) if x.stream == stream) {
                *l = None;
            }
        }
    }
}

/// Release every stream that still exists. Runs when the program ends.
fn release_all() {
    unsafe {
        let live = &mut *(&raw mut LIVE);
        for l in live.iter_mut() {
            if let Some(x) = l.take() {
                // The two parameter blocks start alike: this serves UDP too.
                let mut pb: sys::TCPiopb = core::mem::zeroed();
                pb.ioCRefNum = x.refnum;
                pb.csCode = x.release;
                pb.tcpStream = x.stream;
                sys::PBControlSync(addr_of_mut!(pb) as sys::ParmBlkPtr);
            }
        }
    }
}

/// The `.IPP` driver, open.
#[derive(Clone, Copy)]
pub struct MacTcp {
    refnum: i16,
    _main_only: crate::main_thread::MainThreadOnly,
}

impl MacTcp {
    /// Open the `.IPP` driver. It stays open: a program does not close it.
    pub fn open() -> MacTcpResult<Self> {
        crate::main_thread::assert_main("net::mactcp::MacTcp::open");
        let mut refnum: i16 = 0;
        let err = unsafe { sys::OpenDriver(b"\x04.IPP".as_ptr() as sys::ConstStringPtr, &mut refnum) };
        if err != 0 {
            return Err(err);
        }
        crate::processes::at_exit(release_all);
        Ok(Self { refnum, _main_only: crate::main_thread::MainThreadOnly })
    }

    /// The driver's reference number.
    pub fn refnum(&self) -> i16 {
        self.refnum
    }

    /// This Mac's address and its net mask.
    pub fn local_addr(&self) -> MacTcpResult<(Ipv4Addr, Ipv4Addr)> {
        let mut pb: sys::GetAddrParamBlock = unsafe { core::mem::zeroed() };
        pb.ioCRefNum = self.refnum;
        pb.csCode = IPCTL_GET_ADDR;
        let err = unsafe { sys::PBControlSync(addr_of_mut!(pb) as sys::ParmBlkPtr) };
        if err != 0 {
            return Err(err);
        }
        Ok((Ipv4Addr::from_bits(pb.ourAddress), Ipv4Addr::from_bits(pb.ourNetMask)))
    }

    /// Open a TCP connection. `timeout` is the time limit in seconds for the
    /// connection to open (0: the driver's own, about two minutes).
    pub fn tcp_connect(&self, addr: SocketAddrV4, timeout: u8) -> MacTcpResult<TcpStream> {
        // One block: the parameter block, then the two entries of a send's
        // data list.
        let pb = new_block(size_of::<sys::TCPiopb>() + 2 * size_of::<sys::wdsEntry>())? as *mut sys::TCPiopb;
        let buf = match new_block(TCP_BUFFER as usize) {
            Ok(b) => b,
            Err(e) => {
                unsafe { sys::DisposePtr(pb as sys::Ptr) };
                return Err(e);
            }
        };
        let mut stream = TcpStream { refnum: self.refnum, pb, buf, stream: null_mut() };
        unsafe {
            (*pb).csParam.create = sys::TCPCreatePB {
                rcvBuff: buf as sys::Ptr,
                rcvBuffLen: TCP_BUFFER,
                notifyProc: null_mut(),
                userDataPtr: null_mut(),
            };
            // Without a stream the buffers are freed when `stream` is dropped.
            stream.call(TCP_CREATE)?;
            stream.stream = (*pb).tcpStream;
            track(stream.stream, self.refnum, TCP_RELEASE);

            let mut open: sys::TCPOpenPB = core::mem::zeroed();
            open.ulpTimeoutValue = timeout;
            open.ulpTimeoutAction = TIMEOUT_ABORT;
            open.validityFlags = TIMEOUT_VALID;
            open.remoteHost = addr.ip().to_bits();
            open.remotePort = addr.port();
            (*pb).csParam.open = open;
            stream.call(TCP_ACTIVE_OPEN)?;
        }
        Ok(stream)
    }

    /// Open a UDP stream on a local port (0: the driver picks one).
    pub fn udp_open(&self, local_port: u16) -> MacTcpResult<UdpSocket> {
        let pb = new_block(size_of::<sys::UDPiopb>() + 2 * size_of::<sys::wdsEntry>())? as *mut sys::UDPiopb;
        let buf = match new_block(UDP_BUFFER as usize) {
            Ok(b) => b,
            Err(e) => {
                unsafe { sys::DisposePtr(pb as sys::Ptr) };
                return Err(e);
            }
        };
        let mut socket = UdpSocket { refnum: self.refnum, pb, buf, stream: null_mut(), port: 0 };
        unsafe {
            let mut create: sys::UDPCreatePB = core::mem::zeroed();
            create.rcvBuff = buf as sys::Ptr;
            create.rcvBuffLen = UDP_BUFFER;
            create.localPort = local_port;
            (*pb).csParam.create = create;
            socket.call(UDP_CREATE)?;
            socket.stream = (*pb).udpStream;
            track(socket.stream, self.refnum, UDP_RELEASE);
            socket.port = (*pb).csParam.create.localPort;
        }
        Ok(socket)
    }
}

/// Start a control call and wait for the driver to finish it. The parameter
/// block starts like every Device Manager block, so one function serves TCP
/// and UDP: `pb` points at a `TCPiopb` or a `UDPiopb`.
unsafe fn control(pb: *mut sys::TCPiopb, refnum: i16, code: i16) -> MacTcpResult<()> {
    (*pb).ioCompletion = core::mem::zeroed();
    (*pb).ioCRefNum = refnum;
    (*pb).csCode = code;
    (*pb).ioResult = 1; // in progress
    let err = sys::PBControlAsync(pb as sys::ParmBlkPtr);
    if err != 0 {
        return Err(err);
    }
    // The driver sets ioResult at interrupt time.
    while read_volatile(addr_of!((*pb).ioResult)) > 0 {
        give_time();
    }
    match (*pb).ioResult {
        0 => Ok(()),
        err => Err(err),
    }
}

/// A TCP connection.
pub struct TcpStream {
    refnum: i16,
    pb: *mut sys::TCPiopb,
    buf: *mut u8,
    stream: sys::StreamPtr,
}

impl TcpStream {
    unsafe fn call(&mut self, code: i16) -> MacTcpResult<()> {
        (*self.pb).tcpStream = self.stream;
        control(self.pb, self.refnum, code)
    }

    /// The data list of a send, after the parameter block.
    fn wds(&self) -> *mut sys::wdsEntry {
        unsafe { (self.pb as *mut u8).add(size_of::<sys::TCPiopb>()) as *mut sys::wdsEntry }
    }

    /// Send all of `data` (65,535 bytes at most). `timeout` is in seconds.
    pub fn send(&mut self, data: &[u8], timeout: u8) -> MacTcpResult<()> {
        if data.is_empty() {
            return Ok(());
        }
        let length = u16::try_from(data.len()).map_err(|_| -23007i16)?; // invalidLength
        unsafe {
            let wds = self.wds();
            wds.write_unaligned(sys::wdsEntry { length, ptr: data.as_ptr() as sys::Ptr });
            wds.add(1).write_unaligned(sys::wdsEntry { length: 0, ptr: null_mut() });
            let mut send: sys::TCPSendPB = core::mem::zeroed();
            send.ulpTimeoutValue = timeout;
            send.ulpTimeoutAction = TIMEOUT_ABORT;
            send.validityFlags = TIMEOUT_VALID;
            send.pushFlag = 1;
            send.wdsPtr = wds as sys::Ptr;
            (*self.pb).csParam.send = send;
            self.call(TCP_SEND)
        }
    }

    /// Receive up to `buf.len()` bytes: the count, or 0 when the other side
    /// has closed. `timeout` is in seconds (0: wait without limit); when it
    /// passes with no data the error is [`COMMAND_TIMEOUT`].
    pub fn recv(&mut self, buf: &mut [u8], timeout: u8) -> MacTcpResult<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        unsafe {
            let mut receive: sys::TCPReceivePB = core::mem::zeroed();
            receive.commandTimeoutValue = timeout;
            receive.rcvBuff = buf.as_mut_ptr() as sys::Ptr;
            receive.rcvBuffLen = buf.len().min(0xFFFF) as u16;
            (*self.pb).csParam.receive = receive;
            match self.call(TCP_RCV) {
                Ok(()) => Ok((*self.pb).csParam.receive.rcvBuffLen as usize),
                Err(CONNECTION_CLOSING) => Ok(0),
                Err(e) => Err(e),
            }
        }
    }

    /// Say that no more data will be sent. Data can still arrive.
    pub fn close(&mut self, timeout: u8) -> MacTcpResult<()> {
        unsafe {
            let mut close: sys::TCPClosePB = core::mem::zeroed();
            close.ulpTimeoutValue = timeout;
            close.ulpTimeoutAction = TIMEOUT_ABORT;
            close.validityFlags = TIMEOUT_VALID;
            (*self.pb).csParam.close = close;
            self.call(TCP_CLOSE)
        }
    }
}

impl Drop for TcpStream {
    fn drop(&mut self) {
        unsafe {
            if !self.stream.is_null() {
                // Ends the connection if it is open, and gives the buffer back.
                (*self.pb).csParam = core::mem::zeroed();
                let _ = self.call(TCP_RELEASE);
                untrack(self.stream);
            }
            sys::DisposePtr(self.buf as sys::Ptr);
            sys::DisposePtr(self.pb as sys::Ptr);
        }
    }
}

/// A UDP stream: one local port.
pub struct UdpSocket {
    refnum: i16,
    pb: *mut sys::UDPiopb,
    buf: *mut u8,
    stream: sys::StreamPtr,
    port: u16,
}

impl UdpSocket {
    unsafe fn call(&mut self, code: i16) -> MacTcpResult<()> {
        (*self.pb).udpStream = self.stream;
        control(self.pb as *mut sys::TCPiopb, self.refnum, code)
    }

    /// The local port.
    pub fn local_port(&self) -> u16 {
        self.port
    }

    /// Send one datagram.
    pub fn send_to(&mut self, data: &[u8], addr: SocketAddrV4) -> MacTcpResult<()> {
        let length = u16::try_from(data.len()).map_err(|_| -23007i16)?;
        unsafe {
            let wds = (self.pb as *mut u8).add(size_of::<sys::UDPiopb>()) as *mut sys::wdsEntry;
            wds.write_unaligned(sys::wdsEntry { length, ptr: data.as_ptr() as sys::Ptr });
            wds.add(1).write_unaligned(sys::wdsEntry { length: 0, ptr: null_mut() });
            let mut send: sys::UDPSendPB = core::mem::zeroed();
            send.remoteHost = addr.ip().to_bits();
            send.remotePort = addr.port();
            send.wdsPtr = wds as sys::Ptr;
            send.checkSum = 1;
            (*self.pb).csParam.send = send;
            self.call(UDP_WRITE)
        }
    }

    /// Wait for one datagram: its length (what fits in `buf`) and its
    /// sender. `timeout` is in seconds, 2 at least (0: wait without limit);
    /// when it passes the error is [`COMMAND_TIMEOUT`].
    pub fn recv_from(&mut self, buf: &mut [u8], timeout: u16) -> MacTcpResult<(usize, SocketAddrV4)> {
        unsafe {
            let mut receive: sys::UDPReceivePB = core::mem::zeroed();
            receive.timeOut = timeout;
            (*self.pb).csParam.receive = receive;
            self.call(UDP_READ)?;
            // The datagram is in the stream's buffer until it is given back.
            let got = (*self.pb).csParam.receive;
            let n = (got.rcvBuffLen as usize).min(buf.len());
            core::ptr::copy_nonoverlapping(got.rcvBuff as *const u8, buf.as_mut_ptr(), n);
            let from = SocketAddrV4::new(Ipv4Addr::from_bits(got.remoteHost), got.remotePort);
            if got.rcvBuffLen != 0 {
                let _ = self.call(UDP_BFR_RETURN);
            }
            Ok((n, from))
        }
    }
}

impl Drop for UdpSocket {
    fn drop(&mut self) {
        unsafe {
            if !self.stream.is_null() {
                (*self.pb).csParam = core::mem::zeroed();
                let _ = self.call(UDP_RELEASE);
                untrack(self.stream);
            }
            sys::DisposePtr(self.buf as sys::Ptr);
            sys::DisposePtr(self.pb as sys::Ptr);
        }
    }
}

// ============================================================================
// The name resolver
// ============================================================================

/// The resolver's calls, by the selector its entry point takes.
const OPEN_RESOLVER: i32 = 1;
const CLOSE_RESOLVER: i32 = 2;
const STR_TO_ADDR: i32 = 3;

/// A result procedure in 68k code that does nothing: it takes its two
/// arguments off the stack (`movea.l (sp)+,a0; addq.l #8,sp; jmp (a0)`).
/// The resolver needs one; [`Resolver::resolve`] watches the result record.
static NO_RESULT: [u16; 3] = [0x205F, 0x508F, 0x4ED0];

/// The name resolver (DNR): 68k code in a `dnrp` resource, which MacTCP
/// keeps in its control panel and Open Transport in the System file.
pub struct Resolver {
    code: sys::Handle,
}

/// The record a lookup fills in, and the name it looks up, in one block
/// that does not move: the resolver writes to it when the answer arrives.
#[repr(C)]
struct Lookup {
    info: sys::hostInfo,
    name: [u8; 256],
}

impl Resolver {
    /// Find the resolver and open it. Needs TCP/IP set up: with no address
    /// the result is `ipNoCnfgErr` (-23002).
    pub fn open(ip: &MacTcp) -> MacTcpResult<Self> {
        if ip.local_addr()?.0.to_bits() == 0 {
            return Err(-23002);
        }
        let code = unsafe { find_resolver() };
        if code.is_null() {
            return Err(-192); // resNotFound
        }
        unsafe { sys::HLock(code) };
        let resolver = Self { code };
        match unsafe { resolver.call(OPEN_RESOLVER, 0, 0, 0, 0) } {
            0 => Ok(resolver),
            err => {
                unsafe { sys::DisposeHandle(code) };
                core::mem::forget(resolver);
                Err(err)
            }
        }
    }

    /// Call the resolver's entry point with a selector and four arguments.
    /// The result is the low word of what it returns (Open Transport's
    /// resolver leaves other bits above it).
    unsafe fn call(&self, selector: i32, a: i32, b: i32, c: i32, d: i32) -> i16 {
        let entry = *self.code as *const c_void;
        #[cfg(target_arch = "powerpc")]
        {
            extern "C" {
                #[link_name = "__imp_CallUniversalProc"]
                fn CallUniversalProc(entry: *const c_void, info: u32, s: i32, a: i32, b: i32, c: i32, d: i32) -> i32;
            }
            // 68k code with the C convention: a 4-byte result and five
            // 4-byte arguments on the stack.
            const INFO: u32 = 1 | (3 << 4) | (3 << 6) | (3 << 8) | (3 << 10) | (3 << 12) | (3 << 14);
            CallUniversalProc(entry, INFO, selector, a, b, c, d) as i16
        }
        #[cfg(not(target_arch = "powerpc"))]
        {
            // The resolver is MPW C code, which may change D2: the glue's
            // call keeps the registers a compiler today expects kept.
            let args = [selector, a, b, c, d];
            sys::mpw_call(entry, &args) as i16
        }
    }

    /// Look up a host name, or read a dotted address. `timeout` is in
    /// seconds; when it passes the error is [`COMMAND_TIMEOUT`].
    pub fn resolve(&self, name: &str, timeout: u32) -> MacTcpResult<Ipv4Addr> {
        if name.is_empty() || name.len() > 254 || name.bytes().any(|b| b == 0) {
            return Err(-23041); // nameSyntaxErr
        }
        let lookup = new_block(size_of::<Lookup>())? as *mut Lookup;
        unsafe {
            let text = addr_of_mut!((*lookup).name) as *mut u8;
            core::ptr::copy_nonoverlapping(name.as_ptr(), text, name.len());
            let info = addr_of_mut!((*lookup).info);
            let code = addr_of!((*info).rtnCode);
            let started = self.call(STR_TO_ADDR, text as i32, info as i32, NO_RESULT.as_ptr() as i32, 0);
            if started as i32 == CACHE_FAULT {
                // The answer comes later: the resolver sets rtnCode.
                let limit = sys::TickCount().wrapping_add(timeout.saturating_mul(60));
                while read_volatile(code) == CACHE_FAULT {
                    if (sys::TickCount().wrapping_sub(limit) as i32) > 0 {
                        // The resolver still holds the block: leave it.
                        return Err(COMMAND_TIMEOUT);
                    }
                    give_time();
                }
            } else if started != 0 {
                sys::DisposePtr(lookup as sys::Ptr);
                return Err(started);
            }
            let result = read_volatile(code);
            let addr = (*info).addr[0];
            sys::DisposePtr(lookup as sys::Ptr);
            match result {
                0 => Ok(Ipv4Addr::from_bits(addr)),
                err => Err(err as i16),
            }
        }
    }
}

impl Drop for Resolver {
    fn drop(&mut self) {
        unsafe {
            self.call(CLOSE_RESOLVER, 0, 0, 0, 0);
            sys::DisposeHandle(self.code);
        }
    }
}

const fn four(code: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*code)
}

/// Look in one folder for the TCP/IP or MacTCP control panel (type `cdev`,
/// creator `ztcp` or `mtcp`) and open its resource fork: its reference
/// number, or -1.
unsafe fn open_panel(vol: i16, dir: i32) -> i16 {
    let mut name = [0u8; 256];
    let mut index = 1;
    loop {
        let mut pb: sys::CInfoPBRec = core::mem::zeroed();
        pb.hFileInfo.ioNamePtr = name.as_mut_ptr() as sys::StringPtr;
        pb.hFileInfo.ioVRefNum = vol;
        pb.hFileInfo.ioDirID = dir;
        pb.hFileInfo.ioFDirIndex = index;
        if sys::PBGetCatInfoSync(addr_of_mut!(pb)) != 0 {
            return -1;
        }
        index += 1;
        if pb.hFileInfo.ioFlAttrib & 0x10 != 0 {
            continue; // a folder
        }
        let info = pb.hFileInfo.ioFlFndrInfo;
        let (kind, creator) = (info.fdType, info.fdCreator);
        if kind == four(b"cdev") && (creator == four(b"ztcp") || creator == four(b"mtcp")) {
            let refnum = sys::HOpenResFile(vol, dir, name.as_ptr() as sys::ConstStringPtr, 1);
            if refnum != -1 {
                return refnum;
            }
        }
    }
}

/// Find the resolver's code and detach it from its file: the handle, or null.
unsafe fn find_resolver() -> sys::Handle {
    const ON_SYSTEM_DISK: i16 = -32768;
    let dnrp = four(b"dnrp");
    let mut refnum = -1;
    // FindFolder (A823) is System 7's; before it (MacTCP on System 6) the
    // resolver is looked for in the open resource files only.
    let folders = if crate::compat::trap_available(0xA823) { 3 } else { 0 };
    for &folder in [four(b"ctrl"), four(b"extn"), four(b"macs")].iter().take(folders) {
        let (mut vol, mut dir) = (0i16, 0i32);
        if sys::FindFolder(ON_SYSTEM_DISK, folder, 0, &mut vol, &mut dir) == 0 {
            refnum = open_panel(vol, dir);
            if refnum != -1 {
                break;
            }
        }
    }
    let mut code = if refnum != -1 { sys::Get1IndResource(dnrp, 1) } else { null_mut() };
    if code.is_null() {
        // Open Transport keeps the resolver in the System file.
        code = sys::GetIndResource(dnrp, 1);
    }
    if !code.is_null() {
        sys::DetachResource(code);
    }
    if refnum != -1 {
        sys::CloseResFile(refnum);
    }
    code
}
