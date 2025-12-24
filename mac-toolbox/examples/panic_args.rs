//! Test core::fmt::Arguments structure directly
//!
//! This tests how Arguments handles string pieces
//!
//! Build with:
//!   cargo build --example panic_args --release --target powerpc-unknown-macos9

#![no_std]
#![no_main]

use mac_toolbox::os::delay;
use mac_toolbox::sound::sys_beep;
use mac_toolbox::strings::Pstr255;
use mac_toolbox_sys::{
    ExitToShell, InitDialogs, InitFonts, InitGraf, InitMenus, InitWindows, ParamText, StopAlert,
    TEInit,
};
use core::fmt::Write;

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

// Force no inlining to see what's happening
#[inline(never)]
fn do_write(buf: &mut Pstr255) {
    // This creates an Arguments struct internally
    let _ = write!(buf, "Args test");
}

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

        let mut buf = Pstr255::new();

        // Call through a non-inlined function
        do_write(&mut buf);

        ParamText(buf.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr(), EMPTY.as_ptr());
        StopAlert(PANIC_ALERT_ID, core::ptr::null_mut());
        ExitToShell();
    }
}
