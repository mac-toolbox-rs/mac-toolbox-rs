//! Test QuickDraw drawing primitives with a window.
//!
//! This example creates a window and draws various shapes to demonstrate
//! QuickDraw's drawing capabilities. It:
//! - Initializes QuickDraw and the Window Manager
//! - Creates a window to draw into
//! - Draws lines, rectangles, ovals, and round rectangles
//! - Uses different patterns for filling

#![no_std]
#![no_main]

use mac_toolbox::os::delay;
use mac_toolbox::quickdraw::{
    erase_rect, fill_oval, frame_oval, frame_rect, frame_round_rect, init_graf, line_to, move_to,
    paint_rect, pen_normal, pen_size, Pattern, QDGlobals, Rect,
};
use mac_toolbox::sound::sys_beep;
use mac_toolbox::windows::{init_windows, proc_id, Window};
use mac_toolbox::p;
use mac_toolbox_macros::mac_main;

// Global storage for QuickDraw - must be static for program lifetime
static mut QD: QDGlobals = QDGlobals::new();

/// Draw a simple test pattern of lines.
fn draw_lines() {
    // Reset pen to default
    pen_normal();

    // Draw a diagonal line from top-left of content area
    move_to(20, 30);
    line_to(120, 130);

    // Draw another line (X pattern)
    move_to(20, 130);
    line_to(120, 30);

    // Draw a thicker horizontal line
    pen_size(3, 3);
    move_to(20, 80);
    line_to(120, 80);

    // Reset to normal pen
    pen_normal();
}

/// Draw rectangles in various styles.
fn draw_rectangles() {
    // Frame a rectangle (outline only)
    let r1 = Rect::new(30, 140, 80, 200);
    frame_rect(&r1);

    // Paint a solid rectangle
    let r2 = Rect::new(90, 140, 140, 200);
    paint_rect(&r2);
}

/// Draw ovals in various styles.
fn draw_ovals() {
    // Frame an oval (outline only)
    let r1 = Rect::new(150, 20, 200, 90);
    frame_oval(&r1);

    // Fill an oval with gray pattern
    let r2 = Rect::new(150, 100, 200, 170);
    fill_oval(&r2, &Pattern::GRAY);

    // Fill an oval with dark gray pattern
    let r3 = Rect::new(150, 180, 200, 250);
    fill_oval(&r3, &Pattern::DARK_GRAY);
}

/// Draw round rectangles.
fn draw_round_rects() {
    // Frame a round rect
    let r1 = Rect::new(210, 20, 260, 100);
    frame_round_rect(&r1, 16, 16);

    // Another round rect with different corner radius
    let r2 = Rect::new(210, 110, 260, 190);
    frame_round_rect(&r2, 32, 32);
}

/// Erase a region to show erasing works.
fn test_erase() {
    // First paint a rectangle
    let r = Rect::new(210, 200, 270, 260);
    paint_rect(&r);

    // Wait a moment so we can see it
    delay(30);

    // Then erase part of it
    let erase_r = Rect::new(225, 215, 255, 245);
    erase_rect(&erase_r);
}

#[mac_main]
fn main() {
    // Initialize QuickDraw
    unsafe {
        init_graf(&mut QD);
    }

    // Initialize Window Manager
    init_windows();

    // Create a window to draw into
    // Window bounds are in global (screen) coordinates
    let window_bounds = Rect::new(50, 50, 330, 330);
    let window = Window::new(
        &window_bounds,
        p!("QuickDraw Test"),
        true, // visible
        proc_id::DOCUMENT_PROC,
        true, // has close box
    );

    let window = match window {
        Some(w) => w,
        None => {
            // Window creation failed
            sys_beep(60);
            return;
        }
    };

    // Set the window as our drawing port
    window.set_port();

    // Beep to signal start
    sys_beep(5);
    delay(15);

    // Draw various shapes into the window
    draw_lines();
    draw_rectangles();
    draw_ovals();
    draw_round_rects();
    test_erase();

    // Beep to signal completion
    sys_beep(5);
    delay(30);

    // Keep the window open for a few seconds to see the results
    delay(300); // 5 seconds at 60 ticks/sec

    // Clean up
    window.dispose();
}
