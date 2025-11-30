//! SillyBalls - Classic Mac OS demo drawing colored balls.
//!
//! This is a Rust port of the classic SillyBalls example that demonstrates
//! Color QuickDraw by drawing randomly colored and positioned balls until
//! the mouse button is pressed.
//!
//! Requirements:
//! - Color QuickDraw (System 7 or later, or System 6 with Color QuickDraw)

#![no_std]
#![no_main]

use core::ptr;
use mac_toolbox::quickdraw::{init_graf, inset_rect, move_to, paint_oval, Rect, QDGlobals};
use mac_toolbox::sound::sys_beep;
use mac_toolbox::windows::{init_windows, proc_id, Window};
use mac_toolbox::p;
use mac_toolbox::sys;
use mac_toolbox_macros::mac_main;

// Constants
const BALL_WIDTH: i16 = 20;
const BALL_HEIGHT: i16 = 20;
const LLVM_SIZE: i16 = 8; // Size of text in each ball

// Global storage for QuickDraw - must be static for program lifetime
static mut QD: QDGlobals = QDGlobals::new();

/// Check if the system has Color QuickDraw.
fn has_color_qd() -> bool {
    let mut env = sys::SysEnvRec {
        environsVersion: 0,
        machineType: 0,
        systemVersion: 0,
        processor: 0,
        hasFPU: 0,
        hasColorQD: 0,
        keyBoardType: 0,
        atDrvrVersNum: 0,
        sysVRefNum: 0,
    };

    unsafe {
        let err = sys::SysEnvirons(1, &mut env);
        err == 0 && env.hasColorQD != 0
    }
}

/// Initialize all the Toolbox managers.
fn initialize() -> Option<(Window, Rect)> {
    // Test the computer to be sure we can do color.
    // If not we would crash, which would be bad.
    if !has_color_qd() {
        sys_beep(50);
        return None;
    }

    // Initialize all the needed managers.
    unsafe {
        init_graf(&mut QD);
        sys::InitFonts();
        init_windows();
        sys::InitMenus();
        sys::TEInit();
        sys::InitDialogs(ptr::null_mut());
        sys::InitCursor();
    }

    // To make the Random sequences truly random, we need to make the seed
    // start at a different number. An easy way to do this is to put the
    // current time and date into the seed.
    unsafe {
        sys::GetDateTime(QD.rand_seed_ptr());
    }

    // Make a new window for drawing in, and it must be a color window.
    // The window is full screen size, made smaller to make it more visible.
    let mut wind_rect = unsafe { QD.screen_bounds() };
    inset_rect(&mut wind_rect, 50, 50);

    // Create a color window
    let window_ref = unsafe {
        sys::NewCWindow(
            ptr::null_mut(),                        // wStorage - let system allocate
            wind_rect.as_ptr(),
            p!("LLVM Land").as_ptr(),
            1,                                      // visible
            proc_id::DOCUMENT_PROC,
            -1i32 as sys::WindowRef,                // behind = -1 means frontmost
            0,                                      // no close box (original didn't have one)
            0,                                      // refCon
        )
    };

    if window_ref.is_null() {
        sys_beep(50);
        return None;
    }

    // Set the window as the current port
    unsafe { sys::SetPort(window_ref) };

    // Set smaller font for drawing
    unsafe { sys::TextSize(LLVM_SIZE) };

    Some((Window::from_ptr(window_ref), wind_rect))
}

/// Check if the mouse button is pressed.
fn button() -> bool {
    unsafe { sys::Button() != 0 }
}

/// Get a random number.
fn random() -> i16 {
    unsafe { sys::Random() }
}

/// Draw a new ball at a random location with a random color.
fn new_ball(wind_rect: &Rect) {
    // Make a random new color for the ball.
    let mut ball_color = sys::RGBColor {
        red: random() as u16,
        green: random() as u16,
        blue: random() as u16,
    };

    // Set that color as the new color to use in drawing.
    unsafe { sys::RGBForeColor(&ball_color) };

    // Make a random new location for the ball, normalized to the window size.
    // This makes the Integer from Random into a number that is 0..windRect.bottom
    // and 0..windRect.right. They are normalized so that we don't spend most of
    // our time drawing in places outside of the window.
    let new_top = random() as i32;
    let new_left = random() as i32;
    let new_top = (((new_top + 32767) * wind_rect.bottom() as i32) / 65536) as i16;
    let new_left = (((new_left + 32767) * wind_rect.right() as i32) / 65536) as i16;

    let ball_rect = Rect::new(
        new_top,
        new_left,
        new_top + BALL_HEIGHT,
        new_left + BALL_WIDTH,
    );

    // Move pen to the new location, and paint the colored ball.
    move_to(new_left, new_top);
    paint_oval(&ball_rect);

    // Move the pen to the middle of the new ball position, for the text.
    move_to(
        ball_rect.left() + BALL_WIDTH / 2 - LLVM_SIZE,
        ball_rect.top() + BALL_HEIGHT / 2 + LLVM_SIZE / 2 - 1,
    );

    // Invert the color and draw the text there.
    unsafe {
        sys::InvertColor(&mut ball_color);
        sys::RGBForeColor(&ball_color);
        sys::DrawString(p!("LLVM").as_ptr());
    }
}

#[mac_main]
fn main() {
    let (window, wind_rect) = match initialize() {
        Some(result) => result,
        None => return,
    };

    // Draw balls until mouse button is pressed
    while !button() {
        new_ball(&wind_rect);
    }

    // Clean up
    window.dispose();
}
