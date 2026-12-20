//! The serial ports, through the Serial Driver (`.AIn`/`.AOut` for the
//! modem port, `.BIn`/`.BOut` for the printer port): the networking every
//! Mac has, the Macintosh 128K and 512K included (their drivers are in the
//! 64K ROM). With and without std (std has no serial API).
//!
//! ```rust,ignore
//! use mac_toolbox_core::serial::{Config, Port, SerialPort};
//! let mut port = SerialPort::open(Port::Modem)?;
//! port.configure(Config::new(9600))?;               // 8 data bits, no parity, 1 stop bit
//! port.write(b"hello\r")?;
//! let mut buf = [0u8; 64];
//! let n = port.read_timeout(&mut buf, 60)?;         // what came within a second
//! ```
//!
//! Reading never blocks: [`SerialPort::read`] gives what the driver has
//! received so far (`SerGetBuf`), [`SerialPort::read_timeout`] waits for
//! more up to a number of ticks. The driver's own input buffer is 64 bytes;
//! [`SerialPort::set_input_buffer`] gives it a larger one. Port B is
//! AppleTalk's when AppleTalk is on: opening it then fails (`portInUse`).
//!
//! **Local loop-back** ([`SerialPort::set_local_loopback`]) connects the
//! port's transmitter to its own receiver inside the Zilog 8530 (SCC), so a
//! program can check its serial code with nothing plugged in: what it
//! writes comes back through the driver's receive interrupt as from a
//! cable. It is a diagnostic mode of the chip, set by writing the SCC's
//! register 14 directly (the Serial Driver has no call for it);
//! `set_local_loopback(false)` turns it off (`SerReset` leaves it on).
//! Snow models it from its commit a5040e3d (SCC baud rate generator and loop-back) on.

use crate::error::{OsError, OsResult};
use crate::handle::RawHandle;
use crate::main_thread::MainThreadOnly;
use crate::sys;

/// A serial port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    /// Port A, the modem port (`.AIn`, `.AOut`).
    Modem,
    /// Port B, the printer port (`.BIn`, `.BOut`), also AppleTalk's.
    Printer,
}

impl Port {
    /// The names of the input and output drivers, as Pascal strings.
    #[inline]
    fn driver_names(self) -> (&'static [u8], &'static [u8]) {
        match self {
            Port::Modem => (b"\x04.AIn", b"\x05.AOut"),
            Port::Printer => (b"\x04.BIn", b"\x05.BOut"),
        }
    }
}

/// Parity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    /// No parity bit.
    None,
    /// Odd parity.
    Odd,
    /// Even parity.
    Even,
}

/// How a port sends and receives: the `SerReset` word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// Bits per second: 300 to 57,600 (the Serial Driver's rates; others
    /// are taken to the nearest).
    pub baud: u32,
    /// Data bits: 5 to 8.
    pub data_bits: u8,
    /// Parity.
    pub parity: Parity,
    /// Stop bits times two: 2 (one), 3 (one and a half) or 4 (two).
    pub stop_half_bits: u8,
}

impl Config {
    /// `baud` bits per second, 8 data bits, no parity, one stop bit.
    #[inline]
    pub const fn new(baud: u32) -> Config {
        Config { baud, data_bits: 8, parity: Parity::None, stop_half_bits: 2 }
    }

    /// The `SerReset` configuration word.
    #[inline]
    pub fn to_word(&self) -> i16 {
        // The Serial Driver's divisor: 115,200 / baud - 2, as Serial.h's
        // baud300 (380) to baud57600 (0).
        let baud = self.baud.clamp(300, 57_600);
        let divisor = (115_200 / baud).saturating_sub(2) as u16;
        let data = match self.data_bits {
            5 => 0x0000,
            6 => 0x0800,
            7 => 0x0400,
            _ => 0x0C00,
        };
        let parity = match self.parity {
            Parity::None => 0x0000,
            Parity::Odd => 0x1000,
            Parity::Even => 0x3000,
        };
        let stop = match self.stop_half_bits {
            3 => 0x8000,
            4 => 0xC000,
            _ => 0x4000,
        };
        (divisor | data | parity | stop) as i16
    }
}

/// What `SerStatus` reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SerialStatus {
    /// Errors since the last status call: software overrun 1, parity 16,
    /// hardware overrun 32, framing 64.
    pub errors: u8,
    /// Input held by XOff (the driver's).
    pub xoff_sent: bool,
    /// A read is pending.
    pub read_pending: bool,
    /// A write is pending.
    pub write_pending: bool,
    /// CTS is asserted (clear to send).
    pub cts: bool,
}

/// An open serial port: its two drivers, input and output. Closed when
/// dropped (`KillIO`, the driver's own buffer put back, `CloseDriver`).
/// Main thread only.
pub struct SerialPort {
    port: Port,
    input: i16,
    output: i16,
    config: Option<Config>,
    buffer: Option<RawHandle>,
    _main_only: MainThreadOnly,
}

impl SerialPort {
    /// Opens the port's output and input drivers (`OpenDriver`; the
    /// `RAMSDOpen` of the SDK does the same).
    #[inline]
    pub fn open(port: Port) -> OsResult<SerialPort> {
        crate::main_thread::assert_main("serial::SerialPort::open");
        let (input_name, output_name) = port.driver_names();
        let (mut input, mut output) = (0i16, 0i16);
        OsError::check(unsafe { sys::OpenDriver(output_name.as_ptr(), &mut output) })?;
        OsError::check(unsafe { sys::OpenDriver(input_name.as_ptr(), &mut input) })?;
        Ok(SerialPort { port, input, output, config: None, buffer: None, _main_only: MainThreadOnly })
    }

    /// Which port this is.
    #[inline]
    pub fn port(&self) -> Port {
        self.port
    }

    /// The input and output drivers' reference numbers.
    #[inline]
    pub fn ref_nums(&self) -> (i16, i16) {
        (self.input, self.output)
    }

    /// Sets the speed and format of both drivers (`SerReset`, `Control`
    /// code 8).
    #[inline]
    pub fn configure(&mut self, config: Config) -> OsResult<()> {
        let word = config.to_word();
        unsafe {
            OsError::check(sys::Control(self.output, 8, &word as *const i16 as *const _))?;
            OsError::check(sys::Control(self.input, 8, &word as *const i16 as *const _))?;
        }
        self.config = Some(config);
        Ok(())
    }

    /// Gives the input driver a buffer of `size` bytes (`SerSetBuf`,
    /// `Control` code 9) in place of its own 64 bytes: a handle, locked for
    /// as long as the port is open. Bytes not yet read are lost.
    #[inline]
    pub fn set_input_buffer(&mut self, size: usize) -> OsResult<()> {
        let size = size.min(32_767);
        let handle = RawHandle::try_new_with_strategy(size, true, crate::handle::AllocStrategy::Application)
            .map_err(|_| OsError(-108))?;
        // Locked high for as long as the port has it (the driver writes into
        // it at interrupt time); disposed of when it is replaced or the port
        // closes, after the driver has its own buffer back.
        // Safety: the handle is new and ours; nothing borrows its contents,
        // and it is never unlocked while the driver has it.
        let start = unsafe { handle.lock_high_raw() };
        #[repr(C, packed(2))]
        struct SetBuf {
            buffer: *mut u8,
            len: i16,
        }
        let param = SetBuf { buffer: start, len: size as i16 };
        let err = unsafe { sys::Control(self.input, 9, &param as *const SetBuf as *const _) };
        OsError::check(err)?;
        // The old buffer (if any) is no longer the driver's: drop it now.
        self.buffer = Some(handle);
        Ok(())
    }

    /// Writes all of `bytes` (synchronous `PBWrite` to the output driver:
    /// returns once the driver has sent them).
    #[inline]
    pub fn write(&mut self, bytes: &[u8]) -> OsResult<usize> {
        crate::main_thread::assert_main("serial::SerialPort::write");
        if bytes.is_empty() {
            return Ok(0);
        }
        let mut count = bytes.len().min(i32::MAX as usize) as i32;
        OsError::check(unsafe { sys::FSWrite(self.output, &mut count, bytes.as_ptr() as *const _) })?;
        Ok(count.max(0) as usize)
    }

    /// The number of bytes received and not yet read (`SerGetBuf`,
    /// `Status` code 2).
    #[inline]
    pub fn available(&self) -> OsResult<usize> {
        let mut param = [0i16; 11];
        OsError::check(unsafe { sys::Status(self.input, 2, param.as_mut_ptr() as sys::Ptr) })?;
        let count = ((param[0] as u16 as u32) << 16) | param[1] as u16 as u32;
        Ok(count as usize)
    }

    /// Reads what has been received, up to `buf.len()` bytes, without
    /// waiting: 0 when nothing has come.
    #[inline]
    pub fn read(&mut self, buf: &mut [u8]) -> OsResult<usize> {
        crate::main_thread::assert_main("serial::SerialPort::read");
        let ready = self.available()?.min(buf.len());
        if ready == 0 {
            return Ok(0);
        }
        let mut count = ready as i32;
        OsError::check(unsafe { sys::FSRead(self.input, &mut count, buf.as_mut_ptr() as *mut _) })?;
        Ok(count.max(0) as usize)
    }

    /// Reads until `buf` is full or `ticks` (sixtieths of a second) have
    /// gone by; gives the number of bytes read. Calls `SystemTask` while it
    /// waits, so desk accessories keep running.
    #[inline]
    pub fn read_timeout(&mut self, buf: &mut [u8], ticks: u32) -> OsResult<usize> {
        let start = unsafe { sys::TickCount() };
        let mut got = 0;
        while got < buf.len() {
            got += self.read(&mut buf[got..])?;
            if got == buf.len() || unsafe { sys::TickCount() }.wrapping_sub(start) >= ticks {
                break;
            }
            unsafe { sys::SystemTask() };
        }
        Ok(got)
    }

    /// The driver's status (`SerStatus`, `Status` code 8).
    #[inline]
    pub fn status(&self) -> OsResult<SerialStatus> {
        let mut param = [0i16; 11];
        OsError::check(unsafe { sys::Status(self.input, 8, param.as_mut_ptr() as sys::Ptr) })?;
        let bytes: [u8; 6] = {
            let mut b = [0u8; 6];
            for (i, word) in param.iter().take(3).enumerate() {
                b[2 * i..2 * i + 2].copy_from_slice(&word.to_be_bytes());
            }
            b
        };
        // SerStaRec: cumErrs, xOffSent, rdPend, wrPend, ctsHold, xOffHold
        Ok(SerialStatus {
            errors: bytes[0],
            xoff_sent: bytes[1] != 0,
            read_pending: bytes[2] != 0,
            write_pending: bytes[3] != 0,
            cts: bytes[4] == 0,
        })
    }

    /// Turns the SCC's local loop-back on or off for this port (see the
    /// module's documentation). It writes the SCC's register 14 directly
    /// (`$11` on, `$01` off: the baud rate generator on, clocked from RTxC,
    /// as the Serial Driver sets it): `SerReset` does not write that bit.
    #[inline]
    pub fn set_local_loopback(&mut self, on: bool) -> OsResult<()> {
        crate::main_thread::assert_main("serial::SerialPort::set_local_loopback");
        #[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
        unsafe {
            // SCCWr ($1DC): the chip's write base; channel A's control
            // register is at +2, channel B's at +0. Register 14: bit 4 local
            // loop-back, bit 0 baud rate generator on. The two writes (the
            // register's number, then its value) must not be split by the
            // driver's interrupt, which uses the same pointer register.
            let base = core::ptr::read_volatile(0x1DC as *const u32) as usize;
            let control = (base + if self.port == Port::Modem { 2 } else { 0 }) as *mut u8;
            let status = interrupts_off();
            core::ptr::write_volatile(control, 14);
            core::ptr::write_volatile(control, if on { 0x11 } else { 0x01 });
            interrupts_restore(status);
            Ok(())
        }
        #[cfg(not(all(target_arch = "m68k", not(target_os = "aux"))))]
        {
            let _ = on;
            Err(OsError(-4)) // unimpErr: only on a 68k Mac's SCC
        }
    }
}

impl core::fmt::Debug for SerialPort {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SerialPort").field("port", &self.port).field("input", &self.input)
            .field("output", &self.output).finish()
    }
}

impl Drop for SerialPort {
    fn drop(&mut self) {
        unsafe {
            sys::KillIO(self.output);
            sys::KillIO(self.input);
            if self.buffer.is_some() {
                // The driver's own buffer back before ours is freed.
                let param: [i16; 3] = [0; 3];
                sys::Control(self.input, 9, param.as_ptr() as *const _);
            }
            sys::CloseDriver(self.input);
            sys::CloseDriver(self.output);
        }
        self.buffer = None;
    }
}

/// Raises the processor's interrupt mask to 7 and gives the old status
/// register (`move.w sr,d0; ori.w #$0700,sr`): a 68k Mac runs programs in
/// supervisor mode (not A/UX, where this is not compiled).
#[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
#[inline(always)]
unsafe fn interrupts_off() -> u16 {
    let status: u32;
    core::arch::asm!(".short 0x40C0, 0x007C, 0x0700", lateout("d0") status);
    status as u16
}

/// Puts the status register back (`move.w d0,sr`).
#[cfg(all(target_arch = "m68k", not(target_os = "aux")))]
#[inline(always)]
unsafe fn interrupts_restore(status: u16) {
    core::arch::asm!(".short 0x46C0", in("d0") status as u32);
}
