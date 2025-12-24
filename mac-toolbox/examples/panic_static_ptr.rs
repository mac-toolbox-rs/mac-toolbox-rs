//! Test static string pointer relocation
//!
//! This tests whether R_PPC_ADDR32 relocations to .rodata strings work correctly
//! WITHOUT using core::fmt machinery.
//!
//! Build with:
//!   cargo build --example panic_static_ptr --release --target powerpc-unknown-macos9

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

// Static string in .rodata - this will have R_PPC_ADDR32 relocation
static TEST_STRING: &[u8] = b"Static test!";

fn main() {
    sys_beep(10);
    delay(30);

    static EMPTY: [u8; 1] = [0];

    unsafe {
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

        // Build Pascal string manually from the static string
        static mut PSTR_BUF: [u8; 256] = [0; 256];
        let buf = core::ptr::addr_of_mut!(PSTR_BUF).cast::<u8>();

        // Length byte
        let len = TEST_STRING.len();
        *buf = len as u8;

        // Copy string bytes
        for (i, &byte) in TEST_STRING.iter().enumerate() {
            *buf.add(1 + i) = byte;
        }

        ParamText(buf, EMPTY.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr());
        StopAlert(PANIC_ALERT_ID, core::ptr::null_mut());
        ExitToShell();
    }
}
