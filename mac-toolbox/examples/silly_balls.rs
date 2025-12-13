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

use mac_toolbox::events::button;
use mac_toolbox::os::sys_environs;
use mac_toolbox::p;
use mac_toolbox::quickdraw::{random, GraphicsPen, RGBColor, Rect};
use mac_toolbox::sound::sys_beep;
use mac_toolbox::MacApp;
use mac_toolbox_macros::mac_main;

// Constants
const BALL_WIDTH: i16 = 20;
const BALL_HEIGHT: i16 = 20;
const BALL_SIZE: i16 = 8; // Size of text in each ball

/// Draw a new ball at a random location with a random color.
fn new_ball(port: &GraphicsPen, wind_rect: &Rect) {
    // Make a random new color for the ball.
    let mut ball_color = RGBColor::new(random() as u16, random() as u16, random() as u16);

    // Set that color as the new color to use in drawing.
    port.rgb_fore_color(&ball_color);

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
    port.move_to(new_left, new_top);
    port.paint_oval(&ball_rect);

    // Move the pen to the middle of the new ball position, for the text.
    port.move_to(
        ball_rect.left() + BALL_WIDTH / 2 - BALL_SIZE,
        ball_rect.top() + BALL_HEIGHT / 2 + BALL_SIZE / 2 - 1,
    );

    // Invert the color and draw the text there.
    ball_color.invert();
    port.rgb_fore_color(&ball_color);
    port.draw_string(p!("Rust"));
}

#[mac_main]
fn main() -> Result<(), ()> {
    // Test the computer to be sure we can do color.
    // If not we would crash, which would be bad.
    let env = sys_environs().ok_or(())?;
    if !env.has_color_qd() {
        sys_beep(50);
        return Err(());
    }

    // Initialize all the needed managers using MacApp's typestate pattern.
    // This ensures proper initialization order at compile time.
    let app = MacApp::new().init_all();
    let qd = app.qd();

    // Make a new window for drawing in, and it must be a color window.
    // The window is full screen size, made smaller to make it more visible.
    let wind_rect = qd.screen_bounds().inset_by(50, 50);

    // Convert to EventContext for window operations
    let mut ctx = app.into_context();

    // Create a color window using the convenience method
    let handle = ctx.create_window(&wind_rect, p!("Rust Land"), false).unwrap();
    handle.show();

    // Set as current port, erase the window content, and set font size
    let port = ctx.set_port(&handle);
    let local_rect = wind_rect.to_local();
    port.erase_rect(&local_rect);
    port.text_size(BALL_SIZE);

    // Draw balls until mouse button is pressed
    while !button() {
        new_ball(&port, &wind_rect);
    }

    // Explicitly close the window (consumes the WindowHandle)
    ctx.close_window(handle);
    Ok(())
}
