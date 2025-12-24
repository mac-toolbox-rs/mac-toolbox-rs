//! Raw panic test - manually write bytes to avoid fmt machinery
//!
//! This tests whether the issue is in core::fmt or in slice handling
//!
//! Build with:
//!   cargo build --example panic_raw --release --target powerpc-unknown-macos9

#![no_std]
#![no_main]

use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox_sys::{
    ExitToShell, InitDialogs, InitFonts, InitGraf, InitMenus, InitWindows, ParamText, StopAlert,
    TEInit,
};

const PANIC_ALERT_ID: i16 = 32100;

extern "C" {
    #[link_name = "ExitToShell"]
    fn exit_to_shell() -> !;
}

#[no_mangle]
pub extern "C" fn __start() -> ! {
    main();
    unsafe { exit_to_shell() }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { exit_to_shell() }
}

fn main() {
    // Beep once to show we started
    sys_beep(10);
    delay(30);

    // Manually construct a Pascal string with known bytes
    // "Test message" = 12 chars
    static mut PSTR_BUF: [u8; 256] = [0; 256];
    static EMPTY: [u8; 1] = [0];

    unsafe {
        // Initialize Toolbox
        static mut QD_GLOBALS: [u8; 206] = [0; 206];
        InitGraf(
            core::ptr::addr_of_mut!(QD_GLOBALS)
                .cast::<u8>()
                .add(206)
                .cast(),
        );
        InitFonts();
        InitWindows();
        InitMenus();
        TEInit();
        InitDialogs(core::ptr::null_mut());

        let buf = core::ptr::addr_of_mut!(PSTR_BUF).cast::<u8>();

        // Write "Test message" manually byte by byte
        // T=84, e=101, s=115, t=116, space=32, m=109, e=101, s=115, s=115, a=97, g=103, e=101
        *buf.add(0) = 12; // length
        *buf.add(1) = b'T';
        *buf.add(2) = b'e';
        *buf.add(3) = b's';
        *buf.add(4) = b't';
        *buf.add(5) = b' ';
        *buf.add(6) = b'm';
        *buf.add(7) = b'e';
        *buf.add(8) = b's';
        *buf.add(9) = b's';
        *buf.add(10) = b'a';
        *buf.add(11) = b'g';
        *buf.add(12) = b'e';

        ParamText(buf, EMPTY.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr());
        StopAlert(PANIC_ALERT_ID, core::ptr::null_mut());
        ExitToShell();
    }
}
