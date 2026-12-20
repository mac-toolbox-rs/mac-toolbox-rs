//! early_serial: the serial ports, the networking the Macintosh 128K and
//! 512K have, on every Mac from the 128K on (no std, no allocator, no
//! `unsafe`).
//!
//! It opens the modem port (`.AOut`/`.AIn`), sets 9600 8-N-1, writes with
//! nothing connected, gives the input driver a 1 KB buffer, then turns on the
//! SCC's local loop-back (the transmitter wired to the receiver inside the
//! chip) and reads back what it writes: 26 bytes, then 200 (more than the
//! driver's own 64-byte buffer). With the loop-back off again nothing comes
//! back. Last it tries the printer port, which AppleTalk takes when it is on.
//! The checks go to the window and to the file "Serial Result".

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

#[path = "common/early_report.rs"]
mod early_report;

use early_report::Report;
use mac_toolbox_core::serial::{Config, Port, SerialPort};
use mac_toolbox_core::{compat, p};
use mac_toolbox_macros::mac_main;

#[mac_main]
fn main() {
    mac_toolbox_core::init::init_all();
    let mut report = Report::new(p!("Early Serial"), p!("Serial Result"));
    report.line(format_args!("64K ROM {}", compat::is_64k_rom() as u8));

    match SerialPort::open(Port::Modem) {
        Err(e) => report.check(false, "open modem port", format_args!("{:?}", e)),
        Ok(mut port) => {
            let (input, output) = port.ref_nums();
            report.check(true, "open modem port", format_args!(".AIn {} .AOut {}", input, output));
            let configured = port.configure(Config::new(9600));
            report.check(configured.is_ok(), "SerReset 9600 8-N-1", format_args!("word {:#06x} {:?}",
                Config::new(9600).to_word() as u16, configured));

            let sent = port.write(b"EARLY SERIAL: nothing is connected\r");
            report.check(sent == Ok(35), "write", format_args!("{:?} bytes sent", sent));

            let buffer = port.set_input_buffer(1024);
            report.check(buffer.is_ok(), "SerSetBuf 1 KB", format_args!("{:?}", buffer));

            let looped = port.set_local_loopback(true);
            let message = b"loop-back test 0123456789";
            let sent = port.write(message);
            let mut back = [0u8; 64];
            let got = port.read_timeout(&mut back[..message.len()], 60);
            report.check(looped.is_ok() && sent == Ok(message.len()) && got == Ok(message.len())
                && &back[..message.len()] == message, "loop-back",
                format_args!("{:?} of {} bytes back, equal {}", got, message.len(), &back[..message.len()] == message));

            let mut block = [0u8; 200];
            block.iter_mut().enumerate().for_each(|(i, b)| *b = (i * 13 + 1) as u8);
            let sent = port.write(&block);
            let mut big = [0u8; 200];
            let got = port.read_timeout(&mut big, 120);
            report.check(sent == Ok(200) && got == Ok(200) && big == block, "loop-back 200",
                format_args!("{:?} back (driver's own buffer is 64), equal {}", got, big == block));

            let status = port.status();
            report.check(status.map(|s| s.errors) == Ok(0), "status", format_args!("{:?}", status));

            let off = port.set_local_loopback(false);
            let _ = port.write(b"quiet");
            let got = port.read_timeout(&mut back, 20);
            report.check(off.is_ok() && got == Ok(0), "loop-back off", format_args!("{:?} bytes back", got));
            drop(port);
            report.line(format_args!("modem port closed"));
        }
    }

    match SerialPort::open(Port::Printer) {
        Ok(port) => {
            report.check(true, "printer port", format_args!("free (AppleTalk is off), refs {:?}", port.ref_nums()));
        }
        Err(e) => report.check(e.code() == -97, "printer port", format_args!("{:?} (-97 portInUse: AppleTalk)", e)),
    }

    let _ = report.finish();
    early_report::pause(60);
}
