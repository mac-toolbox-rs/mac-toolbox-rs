//! Net Check - tries both of the Mac's TCP/IP interfaces against a server.
//!
//! The Mac has two programming interfaces for TCP/IP:
//!
//! - **Open Transport** (`mac_toolbox_core::net`), on PowerPC through its
//!   shared libraries and on 68k through Apple's 68k Open Transport
//!   libraries, and
//! - **MacTCP** (`mac_toolbox_core::net::mactcp`): the `.IPP` driver and the
//!   name resolver, which Open Transport keeps working.
//!
//! This program uses each to look up a name, to send a line over TCP and to
//! send a datagram over UDP, and checks that the same bytes come back. It
//! writes one line per step: `ok`, or `FAILED` with the error.
//!
//! The server is an echo server at 10.0.2.2 port 7007, TCP and UDP. That
//! address is the host computer as a guest of QEMU's user network sees it;
//! `tools/net-echo.py` is the server.
//!
//! The last steps use receives that block, which is what `TcpStream::recv`
//! and `UdpSocket::recv_from` do unless told otherwise. They are last
//! because a program stuck in one has to be force-quit.
//!
//! Build: just build-app-example net_check        (PowerPC)
//!        just build-app-example-68k net_check    (68k)

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use core::fmt::Write;

use mac_toolbox_app::prelude::*;
use mac_toolbox_core::net::mactcp::{self, MacTcp};
use mac_toolbox_core::net::{DnsResolver, Ipv4Addr, OTError, OpenTransport, SocketAddrV4, TcpStream, UdpSocket};
use mac_toolbox_core::quickdraw::Rect;
use mac_toolbox_core::strings::Pstr255;
use mac_toolbox_macros::mac_main;

const SERVER: Ipv4Addr = Ipv4Addr::new(10, 0, 2, 2);
const PORT: u16 = 7007;
/// A name to look up. The reserved documentation domain: it always exists.
const NAME: &str = "example.com";
/// How long to wait for an answer, in seconds.
const WAIT: u32 = 15;

#[cfg(target_arch = "m68k")]
const CPU: &str = "68k";
#[cfg(not(target_arch = "m68k"))]
const CPU: &str = "PowerPC";

const MAX_LINES: usize = 20;

struct Check {
    window: Option<WindowHandle>,
    lines: [Pstr255; MAX_LINES],
    count: usize,
    ran: bool,
}

fn window_bounds() -> Rect {
    Rect::new(44, 8, 320, 504)
}

/// Why a step failed, as text.
enum Failure {
    Ot(OTError),
    MacTcp(i16),
    Timeout,
    Mismatch(usize),
}

impl core::fmt::Display for Failure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Failure::Ot(e) => write!(f, "{:?}", e),
            Failure::MacTcp(e) => write!(f, "error {}", e),
            Failure::Timeout => write!(f, "no answer in {} seconds", WAIT),
            Failure::Mismatch(n) => write!(f, "{} bytes came back, not the ones sent", n),
        }
    }
}

impl From<OTError> for Failure {
    fn from(e: OTError) -> Self {
        Failure::Ot(e)
    }
}

impl From<i16> for Failure {
    fn from(e: i16) -> Self {
        Failure::MacTcp(e)
    }
}

use mac_toolbox_core::net::idle;

fn ticks() -> u32 {
    mac_toolbox_core::os::tick_count()
}

/// The line a step sends: it says which Mac and which interface, so the
/// server's log shows who called.
fn message(buf: &mut Pstr255, interface: &str) {
    buf.clear();
    let _ = write!(buf, "net_check {} {}\n", CPU, interface);
}

fn same(sent: &[u8], got: &[u8]) -> Result<(), Failure> {
    if sent == got {
        Ok(())
    } else {
        Err(Failure::Mismatch(got.len()))
    }
}

// ---------------------------------------------------------------------------
// Open Transport
// ---------------------------------------------------------------------------

fn ot_lookup() -> Result<Ipv4Addr, Failure> {
    let dns = DnsResolver::new()?;
    Ok(dns.resolve_one(NAME)?)
}

/// TCP: connect, send a line, and poll for the echo (the endpoint does not
/// block, so the program keeps running while it waits).
fn ot_tcp() -> Result<Ipv4Addr, Failure> {
    let mut text = Pstr255::new();
    message(&mut text, "Open Transport TCP");
    let sent = text.as_bytes();

    let stream = TcpStream::connect(SocketAddrV4::new(SERVER, PORT))?;
    let local = stream.local_addr()?.ip();
    stream.send_all(sent)?;
    stream.set_non_blocking(true);
    let mut got = [0u8; 255];
    let mut n = 0;
    let start = ticks();
    while n < sent.len() {
        n += stream.recv(&mut got[n..])?;
        if ticks().wrapping_sub(start) > WAIT * 60 {
            return Err(Failure::Timeout);
        }
        idle();
    }
    stream.set_non_blocking(false);
    let _ = stream.shutdown();
    same(sent, &got[..n])?;
    Ok(local)
}

/// UDP: send a datagram and poll for the echo.
fn ot_udp() -> Result<u16, Failure> {
    let mut text = Pstr255::new();
    message(&mut text, "Open Transport UDP");
    let sent = text.as_bytes();

    let socket = UdpSocket::new()?;
    socket.send_to(sent, SocketAddrV4::new(SERVER, PORT))?;
    socket.set_non_blocking(true);
    let mut got = [0u8; 255];
    let start = ticks();
    loop {
        match socket.recv_from(&mut got) {
            Ok((n, from)) => {
                same(sent, &got[..n])?;
                return Ok(from.port());
            }
            Err(OTError::NoData) => {}
            Err(e) => return Err(e.into()),
        }
        if ticks().wrapping_sub(start) > WAIT * 60 {
            return Err(Failure::Timeout);
        }
        idle();
    }
}

/// UDP with a receive that blocks.
fn ot_udp_blocking() -> Result<usize, Failure> {
    let mut text = Pstr255::new();
    message(&mut text, "Open Transport UDP, blocking receive");
    let sent = text.as_bytes();

    let socket = UdpSocket::new()?;
    socket.send_to(sent, SocketAddrV4::new(SERVER, PORT))?;
    let mut got = [0u8; 255];
    let (n, _) = socket.recv_from(&mut got)?;
    same(sent, &got[..n])?;
    Ok(n)
}

/// TCP with a receive that blocks, into a buffer larger than the answer.
fn ot_tcp_blocking() -> Result<usize, Failure> {
    let mut text = Pstr255::new();
    message(&mut text, "Open Transport TCP, blocking receive");
    let sent = text.as_bytes();

    let stream = TcpStream::connect(SocketAddrV4::new(SERVER, PORT))?;
    stream.send_all(sent)?;
    let mut got = [0u8; 255];
    let mut n = 0;
    while n < sent.len() {
        let m = stream.recv(&mut got[n..])?;
        if m == 0 {
            break;
        }
        n += m;
    }
    let _ = stream.shutdown();
    same(sent, &got[..n])?;
    Ok(n)
}

// ---------------------------------------------------------------------------
// MacTCP
// ---------------------------------------------------------------------------

fn mactcp_tcp(ip: &MacTcp) -> Result<usize, Failure> {
    let mut text = Pstr255::new();
    message(&mut text, "MacTCP TCP");
    let sent = text.as_bytes();

    let mut stream = ip.tcp_connect(SocketAddrV4::new(SERVER, PORT), WAIT as u8)?;
    stream.send(sent, WAIT as u8)?;
    let mut got = [0u8; 255];
    let mut n = 0;
    while n < sent.len() {
        let m = stream.recv(&mut got[n..sent.len()], WAIT as u8)?;
        if m == 0 {
            break;
        }
        n += m;
    }
    let _ = stream.close(WAIT as u8);
    same(sent, &got[..n])?;
    Ok(n)
}

fn mactcp_udp(ip: &MacTcp) -> Result<u16, Failure> {
    let mut text = Pstr255::new();
    message(&mut text, "MacTCP UDP");
    let sent = text.as_bytes();

    let mut socket = ip.udp_open(0)?;
    socket.send_to(sent, SocketAddrV4::new(SERVER, PORT))?;
    let mut got = [0u8; 255];
    let (n, from) = socket.recv_from(&mut got, WAIT as u16)?;
    same(sent, &got[..n])?;
    Ok(from.port())
}

fn mactcp_lookup(ip: &MacTcp) -> Result<Ipv4Addr, Failure> {
    let resolver = mactcp::Resolver::open(ip)?;
    Ok(resolver.resolve(NAME, WAIT)?)
}

// ---------------------------------------------------------------------------

impl Check {
    /// Add a line and draw it at once: a step can take seconds.
    fn say(&mut self, ctx: &mut Ctx, args: core::fmt::Arguments) {
        if self.count == MAX_LINES {
            return;
        }
        let line = &mut self.lines[self.count];
        line.clear();
        let _ = line.write_fmt(args);
        self.count += 1;
        self.draw_from(ctx, self.count - 1);
    }

    /// The result of one step as a line.
    fn step<T: core::fmt::Display>(&mut self, ctx: &mut Ctx, what: &str, result: Result<T, Failure>) {
        match result {
            Ok(value) => self.say(ctx, format_args!("ok      {}: {}", what, value)),
            Err(e) => self.say(ctx, format_args!("FAILED  {}: {}", what, e)),
        }
    }

    fn draw_from(&self, ctx: &mut Ctx, first: usize) {
        let Some(ref window) = self.window else { return };
        let mut windows = ctx.get::<WindowManager>();
        let port = windows.set_port(window);
        if first == 0 {
            port.erase_rect(&window_bounds().to_local());
        }
        port.text_font(4); // Monaco
        port.text_size(9);
        for (i, line) in self.lines[..self.count].iter().enumerate().skip(first) {
            port.move_to(6, 14 + 13 * i as i16);
            port.draw_string(line);
        }
    }

    fn run(&mut self, ctx: &mut Ctx) {
        self.say(ctx, format_args!("Net Check, {} code. Server {}:{}, name {}", CPU, SERVER, PORT, NAME));

        self.say(ctx, format_args!("Open Transport"));
        match OpenTransport::init() {
            Err(e) => self.say(ctx, format_args!("FAILED  InitOpenTransport: {:?}", e)),
            Ok(ot) => {
                self.say(ctx, format_args!("ok      InitOpenTransport"));
                self.step(ctx, "name lookup", ot_lookup());
                self.step(ctx, "TCP echo, from this Mac's address", ot_tcp());
                self.step(ctx, "UDP echo, answered from port", ot_udp());
                self.say(ctx, format_args!("MacTCP (the .IPP driver)"));
                self.mactcp(ctx);
                self.say(ctx, format_args!("Open Transport, receives that block (last: they may hang)"));
                self.step(ctx, "TCP echo, bytes", ot_tcp_blocking());
                self.step(ctx, "UDP echo, bytes", ot_udp_blocking());
                ot.shutdown();
                self.say(ctx, format_args!("Done. Open Transport is closed. Command-Q quits."));
                return;
            }
        }
        self.say(ctx, format_args!("MacTCP (the .IPP driver)"));
        self.mactcp(ctx);
        self.say(ctx, format_args!("Done. Command-Q quits."));
    }

    fn mactcp(&mut self, ctx: &mut Ctx) {
        let ip = match MacTcp::open() {
            Ok(ip) => ip,
            Err(e) => {
                self.say(ctx, format_args!("FAILED  open .IPP: error {}", e));
                return;
            }
        };
        match ip.local_addr() {
            Ok((addr, mask)) => self.say(ctx, format_args!("ok      this Mac is {}, mask {}", addr, mask)),
            Err(e) => self.say(ctx, format_args!("FAILED  address: error {}", e)),
        }
        self.step(ctx, "name lookup", mactcp_lookup(&ip));
        self.step(ctx, "TCP echo, bytes", mactcp_tcp(&ip));
        self.step(ctx, "UDP echo, answered from port", mactcp_udp(&ip));
    }
}

impl Application for Check {
    fn new() -> Self {
        Self { window: None, lines: [const { Pstr255::new() }; MAX_LINES], count: 0, ran: false }
    }

    fn init(&mut self, ctx: &mut Ctx) {
        let window = ctx.get::<WindowManager>().create(&window_bounds(), p!("Net Check"), true);
        if let Some(ref w) = window {
            w.show();
        }
        self.window = window;
    }

    fn update(&mut self, event: Event, ctx: &mut Ctx) -> Command {
        match event {
            Event::Update(id) => {
                if self.window.as_ref().map(|w| w.id()) == Some(id) {
                    self.draw_from(ctx, 0);
                    // The steps start when the window is first on screen.
                    if !self.ran {
                        self.ran = true;
                        self.run(ctx);
                    }
                }
                Command::None
            }
            Event::MouseDown(event) => {
                let part = event.find_window();
                if let DefaultBehaviorResult::CloseRequested(_) = part.default_behavior(&event, &ctx.drag_bounds()) {
                    return Command::Quit;
                }
                Command::None
            }
            Event::KeyDown(event) => {
                if event.modifiers().command() && matches!(event.char_code(), b'q' | b'Q') {
                    return Command::Quit;
                }
                Command::None
            }
            _ => Command::None,
        }
    }
}

#[mac_main]
fn main() {
    AppBuilder::new().standard().run::<Check>();
}

// A program without std, to show the framework's own networking
// (`mac_toolbox_core::net`, Open Transport and MacTCP), which only such a
// program has. With the feature `std` a program uses `std::net` instead
// (mac-toolbox's examples/net_window.rs, mac-toolbox-app's examples/std_demo.rs).
#[cfg(feature = "std")]
compile_error!(
    "this example shows mac_toolbox_core::net, which exists only without the feature `std`; \
     a program with std uses std::net (see mac-toolbox's examples/net_window.rs)"
);
