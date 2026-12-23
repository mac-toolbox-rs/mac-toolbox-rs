//! TextEdit support for Classic Mac OS.
//!
//! This module provides safe wrappers for the TextEdit (TE) Manager API,
//! enabling single-line and multi-line text input fields.
//!
//! # TextEdit Types
//!
//! This module uses a Handle + Id pattern for safety:
//!
//! - [`TextEditHandle`]: Non-Copy ownership token
//! - [`TextEditId`]: Copy identifier for event handling
//!
//! # TextEdit Lifecycle
//!
//! Unlike controls, TextEdit records are NOT automatically disposed when
//! their window closes. You must either:
//! - Call `dispose()` manually, or
//! - Let `TextEditHandle` drop (which calls `TEDispose`)
//!
//! # Example
//!
//! ```rust,ignore
//! struct MyApp {
//!     name_field: Option<TextEditHandle>,
//! }
//!
//! impl MyApp {
//!     fn setup(&mut self, window: &WindowHandle, ctx: &mut EventContext) {
//!         let bounds = Rect::new(100, 20, 120, 200);
//!         self.name_field = Some(ctx.create_text_field(window, &bounds, ""));
//!     }
//! }
//!
//! impl Application for MyApp {
//!     fn key_down(&mut self, event: KeyEvent, ctx: &mut EventContext) {
//!         if let Some(ref field) = self.name_field {
//!             field.key(event.char_code());
//!         }
//!     }
//!
//!     fn idle(&mut self, ctx: &mut EventContext) {
//!         if let Some(ref field) = self.name_field {
//!             field.idle(); // Cursor blink
//!         }
//!     }
//! }
//! ```

use crate::collections::MacString;
use crate::events::KeyEvent;
use crate::quickdraw::{Point, RGBColor, Rect};
use crate::strings::{mstr, pstr};
use crate::sys;

// ============================================================================
// StyleMode - Strongly-typed bitfield for TESetStyle mode parameter
// ============================================================================

/// Style mode bits for TESetStyle/TEContinuousStyle.
mod style_mode_bits {
    pub const FONT: i16 = 1;
    pub const FACE: i16 = 2;
    pub const SIZE: i16 = 4;
    pub const COLOR: i16 = 8;
    pub const ADD_SIZE: i16 = 16;
    pub const TOGGLE: i16 = 32;
}

/// Style mode flags for TESetStyle/TEContinuousStyle.
///
/// This is a strongly-typed bitfield - you can only combine `StyleMode` with `StyleMode`.
///
/// # Example
/// ```rust,ignore
/// let mode = StyleMode::FACE | StyleMode::TOGGLE;
/// editor.set_style(mode, &style, true);
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StyleMode(i16);

impl StyleMode {
    /// Set font (family) number.
    pub const FONT: Self = Self(style_mode_bits::FONT);
    /// Set character face (bold, italic, etc.).
    pub const FACE: Self = Self(style_mode_bits::FACE);
    /// Set type size.
    pub const SIZE: Self = Self(style_mode_bits::SIZE);
    /// Set RGB color.
    pub const COLOR: Self = Self(style_mode_bits::COLOR);
    /// Set all attributes (font, face, size, color).
    pub const ALL: Self = Self(
        style_mode_bits::FONT
            | style_mode_bits::FACE
            | style_mode_bits::SIZE
            | style_mode_bits::COLOR,
    );
    /// Add to size (relative adjustment).
    pub const ADD_SIZE: Self = Self(style_mode_bits::ADD_SIZE);
    /// Toggle style bits instead of setting.
    pub const TOGGLE: Self = Self(style_mode_bits::TOGGLE);

    /// Create from raw bits.
    #[inline]
    pub const fn from_raw(bits: i16) -> Self {
        Self(bits)
    }

    /// Get the raw i16 value for FFI.
    #[inline]
    pub const fn to_raw(self) -> i16 {
        self.0
    }

    /// Check if a flag is set.
    #[inline]
    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }
}

impl core::ops::BitOr for StyleMode {
    type Output = Self;
    #[inline]
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl core::ops::BitOrAssign for StyleMode {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl core::fmt::Debug for StyleMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut list = f.debug_set();
        if self.contains(Self::FONT) {
            list.entry(&"FONT");
        }
        if self.contains(Self::FACE) {
            list.entry(&"FACE");
        }
        if self.contains(Self::SIZE) {
            list.entry(&"SIZE");
        }
        if self.contains(Self::COLOR) {
            list.entry(&"COLOR");
        }
        if self.contains(Self::ADD_SIZE) {
            list.entry(&"ADD_SIZE");
        }
        if self.contains(Self::TOGGLE) {
            list.entry(&"TOGGLE");
        }
        list.finish()
    }
}

// ============================================================================
// FaceStyle - Strongly-typed bitfield for character face styles
// ============================================================================

/// Face style bits.
mod face_bits {
    pub const BOLD: u8 = 0x01;
    pub const ITALIC: u8 = 0x02;
    pub const UNDERLINE: u8 = 0x04;
    pub const OUTLINE: u8 = 0x08;
    pub const SHADOW: u8 = 0x10;
    pub const CONDENSED: u8 = 0x20;
    pub const EXTENDED: u8 = 0x40;
}

/// Character face style flags (bold, italic, underline, etc.).
///
/// This is a strongly-typed bitfield - you can only combine `FaceStyle` with `FaceStyle`.
///
/// # Example
/// ```rust,ignore
/// let face = FaceStyle::BOLD | FaceStyle::ITALIC;
/// let style = TextStyle::new().with_face(face);
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FaceStyle(u8);

impl FaceStyle {
    /// Normal (no style).
    pub const NORMAL: Self = Self(0);
    /// Bold style.
    pub const BOLD: Self = Self(face_bits::BOLD);
    /// Italic style.
    pub const ITALIC: Self = Self(face_bits::ITALIC);
    /// Underline style.
    pub const UNDERLINE: Self = Self(face_bits::UNDERLINE);
    /// Outline style.
    pub const OUTLINE: Self = Self(face_bits::OUTLINE);
    /// Shadow style.
    pub const SHADOW: Self = Self(face_bits::SHADOW);
    /// Condensed style.
    pub const CONDENSED: Self = Self(face_bits::CONDENSED);
    /// Extended style.
    pub const EXTENDED: Self = Self(face_bits::EXTENDED);

    /// Create from raw bits.
    #[inline]
    pub const fn from_raw(bits: u8) -> Self {
        Self(bits)
    }

    /// Get the raw u8 value for FFI.
    #[inline]
    pub const fn to_raw(self) -> u8 {
        self.0
    }

    /// Check if a style is set.
    #[inline]
    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    /// Check if bold is set.
    #[inline]
    pub const fn is_bold(self) -> bool {
        self.0 & face_bits::BOLD != 0
    }

    /// Check if italic is set.
    #[inline]
    pub const fn is_italic(self) -> bool {
        self.0 & face_bits::ITALIC != 0
    }

    /// Check if underline is set.
    #[inline]
    pub const fn is_underline(self) -> bool {
        self.0 & face_bits::UNDERLINE != 0
    }
}

impl core::ops::BitOr for FaceStyle {
    type Output = Self;
    #[inline]
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl core::ops::BitOrAssign for FaceStyle {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl core::fmt::Debug for FaceStyle {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.0 == 0 {
            return write!(f, "NORMAL");
        }
        let mut list = f.debug_set();
        if self.is_bold() {
            list.entry(&"BOLD");
        }
        if self.is_italic() {
            list.entry(&"ITALIC");
        }
        if self.is_underline() {
            list.entry(&"UNDERLINE");
        }
        if self.contains(Self::OUTLINE) {
            list.entry(&"OUTLINE");
        }
        if self.contains(Self::SHADOW) {
            list.entry(&"SHADOW");
        }
        if self.contains(Self::CONDENSED) {
            list.entry(&"CONDENSED");
        }
        if self.contains(Self::EXTENDED) {
            list.entry(&"EXTENDED");
        }
        list.finish()
    }
}

// ============================================================================
// TextStyle - Text styling attributes
// ============================================================================

/// Text styling attributes for rich text.
///
/// Use builder methods for ergonomic construction:
/// ```rust,ignore
/// let style = TextStyle::new()
///     .with_face(FaceStyle::BOLD | FaceStyle::ITALIC)
///     .with_size(14)
///     .with_color(RGBColor::new(0, 0, 0xFFFF));
/// ```
#[derive(Clone, Debug, Default)]
pub struct TextStyle {
    /// Font family number (0 = system font).
    pub font: i16,
    /// Character face styles (bold, italic, etc.).
    pub face: FaceStyle,
    /// Font size in points.
    pub size: i16,
    /// Text color.
    pub color: RGBColor,
}

impl TextStyle {
    /// Create a new TextStyle with default values.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the face style (builder pattern).
    pub fn with_face(mut self, face: FaceStyle) -> Self {
        self.face = face;
        self
    }

    /// Set the font size (builder pattern).
    pub fn with_size(mut self, size: i16) -> Self {
        self.size = size;
        self
    }

    /// Set the font family (builder pattern).
    pub fn with_font(mut self, font: i16) -> Self {
        self.font = font;
        self
    }

    /// Set the text color (builder pattern).
    pub fn with_color(mut self, color: RGBColor) -> Self {
        self.color = color;
        self
    }

    /// Create a bold style.
    pub fn bold() -> Self {
        Self::new().with_face(FaceStyle::BOLD)
    }

    /// Create an italic style.
    pub fn italic() -> Self {
        Self::new().with_face(FaceStyle::ITALIC)
    }

    /// Create an underline style.
    pub fn underline() -> Self {
        Self::new().with_face(FaceStyle::UNDERLINE)
    }

    /// Check if bold is set.
    #[inline]
    pub fn is_bold(&self) -> bool {
        self.face.is_bold()
    }

    /// Check if italic is set.
    #[inline]
    pub fn is_italic(&self) -> bool {
        self.face.is_italic()
    }

    /// Check if underline is set.
    #[inline]
    pub fn is_underline(&self) -> bool {
        self.face.is_underline()
    }

    /// Convert to the FFI TextStyle struct.
    fn to_sys(&self) -> sys::TextStyle {
        sys::TextStyle {
            tsFont: self.font,
            tsFace: self.face.to_raw(),
            tsSize: self.size,
            tsColor: self.color.to_sys(),
            filler: 0,
        }
    }

    /// Create from FFI TextStyle struct.
    fn from_sys(sys_style: sys::TextStyle) -> Self {
        Self {
            font: sys_style.tsFont,
            face: FaceStyle::from_raw(sys_style.tsFace),
            size: sys_style.tsSize,
            color: RGBColor::from_sys(sys_style.tsColor),
        }
    }
}

// ============================================================================
// TextEditId - Copy identifier for event handling
// ============================================================================

/// A TextEdit identifier for event handling.
///
/// `TextEditId` is a lightweight, `Copy` type used to identify text fields
/// during event processing.
///
/// `TextEditId` does NOT represent ownership and will not dispose the
/// TextEdit record when dropped.
///
/// It borrows the [`TextEditHandle`] it came from (`'a`): the handle's drop
/// disposes of the record (`TEDispose`), so an id cannot outlive it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct TextEditId<'a>(sys::TEHandle, core::marker::PhantomData<&'a TextEditHandle>);

impl TextEditId<'_> {
    /// Create a TextEditId from a raw handle.
    ///
    /// # Safety
    /// The handle must be a TextEdit record from the Toolbox that stays
    /// while the id is used: every method reads and changes it.
    #[inline]
    #[allow(dead_code)]
    pub unsafe fn from_raw(handle: sys::TEHandle) -> Self {
        crate::main_thread::assert_main("textedit::TextEditId::from_raw");
        Self(handle, core::marker::PhantomData)
    }

    /// Get the raw TEHandle.
    #[inline]
    pub fn as_raw(&self) -> sys::TEHandle {
        self.0
    }

    /// Process a keyboard event.
    ///
    /// Call this when the text field has focus and receives a key event.
    /// A key that would make the record hold more than
    /// [`MAX_TEXT_LEN`] bytes is ignored (TextEdit itself does not check,
    /// and past that its 16-bit length goes wrong), and so is one that adds
    /// text when the heap has no room for it or in the low-space state
    /// (`mem::low_space`).
    #[inline]
    pub fn key(&self, char_code: u8) {
        if is_live(self.0) && key_fits(self.0, char_code) {
            unsafe { sys::TEKey(char_code as i16, self.0) }
        }
    }

    /// Process a keyboard event for single-line input.
    ///
    /// Like `key()`, but filters out Return (0x0D) and Enter (0x03) characters
    /// to prevent line breaks in single-line text fields.
    ///
    /// Returns `true` if the key was processed, `false` if it was filtered out.
    #[inline]
    pub fn key_filtered(&self, char_code: u8) -> bool {
        // Filter out Return (0x0D) and Enter (0x03)
        if char_code == 0x0D || char_code == 0x03 || !is_live(self.0) || !key_fits(self.0, char_code) {
            return false;
        }
        unsafe { sys::TEKey(char_code as i16, self.0) }
        true
    }

    /// Handle a mouse click in the text field.
    ///
    /// - `point`: The click location in local coordinates
    /// - `extend`: If true, extends the current selection (shift-click)
    #[inline]
    pub fn click(&self, point: Point, extend: bool) {
        if is_live(self.0) { unsafe { sys::TEClick(point.to_sys(), if extend { 1 } else { 0 }, self.0) } }
    }

    /// Idle processing for cursor blinking.
    ///
    /// Call this regularly (e.g., in your idle handler) to keep the
    /// insertion cursor blinking.
    #[inline]
    pub fn idle(&self) {
        if is_live(self.0) { unsafe { sys::TEIdle(self.0) } }
    }

    /// Activate the text field (show cursor, enable editing).
    #[inline]
    pub fn activate(&self) {
        if is_live(self.0) { unsafe { sys::TEActivate(self.0) } }
    }

    /// Deactivate the text field (hide cursor).
    #[inline]
    pub fn deactivate(&self) {
        if is_live(self.0) { unsafe { sys::TEDeactivate(self.0) } }
    }

    /// Update (redraw) the text field.
    ///
    /// Call this in response to update events.
    #[inline]
    pub fn update(&self, rect: &Rect) {
        if is_live(self.0) { unsafe { sys::TEUpdate(&rect.0, self.0) } }
    }

    /// Cut the selected text to the clipboard (TextEdit's scrap). Nothing
    /// happens when the scrap has no room for it (see [`copy`](Self::copy)).
    #[inline]
    pub fn cut(&self) {
        if is_live(self.0) && te_room(selection_len(self.0)) {
            unsafe { sys::TECut(self.0) }
        }
    }

    /// Copy the selected text to the clipboard (TextEdit's scrap). Nothing
    /// happens when there is no room for it in the heap, or in the
    /// low-space state (`mem::low_space`).
    #[inline]
    pub fn copy(&self) {
        if is_live(self.0) && te_room(selection_len(self.0)) {
            unsafe { sys::TECopy(self.0) }
        }
    }

    /// Paste text from the clipboard (TextEdit's scrap): nothing happens when
    /// the record would then hold more than [`MAX_TEXT_LEN`] bytes, or the
    /// heap has no room for the text (or in the low-space state).
    #[inline]
    pub fn paste(&self) {
        let scrap = unsafe { sys::LMGetTEScrpLength() } as u16 as usize;
        if is_live(self.0) && text_fits(self.0, scrap) {
            unsafe { sys::TEPaste(self.0) }
        }
    }

    /// Delete the selected text (without copying to clipboard).
    #[inline]
    pub fn delete(&self) {
        if is_live(self.0) { unsafe { sys::TEDelete(self.0) } }
    }

    /// Set the text content from a MacRoman string.
    ///
    /// Use with the [`m!`](crate::m) macro for compile-time conversion:
    ///
    /// ```rust,ignore
    /// use mac_toolbox::m;
    ///
    /// editor.set_text(m!("Hello, World!"));
    /// editor.set_text(m!("Long text with éxtended chars..."));
    /// ```
    ///
    /// Only the first [`MAX_TEXT_LEN`] bytes are used: a TextEdit record
    /// holds no more. Nothing changes when the heap has no room for the
    /// text, or in the low-space state (`mem::low_space`): TextEdit does not
    /// check, and on the 128K it then loses text.
    #[inline]
    pub fn set_text(&self, text: &mstr) {
        let bytes = text.as_bytes();
        let bytes = &bytes[..bytes.len().min(MAX_TEXT_LEN)];
        if !is_live(self.0) || !te_room(bytes.len()) {
            return;
        }
        unsafe {
            sys::TESetText(
                bytes.as_ptr() as sys::Ptr,
                bytes.len() as i32,
                self.0,
            )
        }
    }

    /// Set the text content from a Pascal string.
    ///
    /// Convenience method for Pascal strings. See [`set_text`](Self::set_text)
    /// for the primary method using `&mstr`.
    ///
    /// ```rust,ignore
    /// use mac_toolbox::p;
    ///
    /// editor.set_text_pstr(p!("Short label"));
    /// ```
    #[inline]
    pub fn set_text_pstr(&self, text: &pstr) {
        self.set_text(text.as_mstr())
    }

    /// Set the text content from a MacString.
    ///
    /// ```rust,ignore
    /// use mac_toolbox::m;
    /// use mac_toolbox::collections::MacString;
    ///
    /// let s = MacString::from_mstr(m!("Dynamic content"));
    /// editor.set_text_string(&s);
    /// ```
    #[inline]
    pub fn set_text_string(&self, text: &MacString) {
        // `TESetText` copies the text; the string's block stays locked
        // where it is for the call.
        text.with(|text| self.set_text(text))
    }

    /// Copy the text content into a buffer.
    ///
    /// Returns the number of bytes copied. If the buffer is too small,
    /// the text is truncated.
    ///
    /// The text is in MacRoman encoding (ASCII-compatible for 0x00-0x7F).
    pub fn copy_text(&self, buffer: &mut [u8]) -> usize {
        let len = self.len();
        if len == 0 || buffer.is_empty() {
            return 0;
        }

        unsafe {
            let chars_handle = sys::TEGetText(self.0);
            if chars_handle.is_null() {
                return 0;
            }

            // Dereference the handle to get the text pointer
            let text_ptr = *chars_handle;
            if text_ptr.is_null() {
                return 0;
            }

            // Copy up to buffer size
            let copy_len = core::cmp::min(len, buffer.len());
            let src = core::slice::from_raw_parts(text_ptr as *const u8, copy_len);
            buffer[..copy_len].copy_from_slice(src);
            copy_len
        }
    }

    /// Get a temporary view of the text bytes.
    ///
    /// # Safety
    ///
    /// The returned slice is only valid while the TextEdit handle is locked
    /// and no other operations modify the text. The Memory Manager may move
    /// the text data at any time, so use this carefully and briefly.
    ///
    /// For safer access, use `copy_text()` to copy into your own buffer.
    pub unsafe fn text_bytes(&self) -> &[u8] {
        let len = self.len();
        if len == 0 {
            return &[];
        }

        let chars_handle = sys::TEGetText(self.0);
        if chars_handle.is_null() {
            return &[];
        }

        let text_ptr = *chars_handle;
        if text_ptr.is_null() {
            return &[];
        }

        core::slice::from_raw_parts(text_ptr as *const u8, len)
    }

    /// Get the length of the text in bytes.
    #[inline]
    pub fn len(&self) -> usize {
        unsafe {
            let te_rec = *self.0;
            if te_rec.is_null() {
                0
            } else {
                // The ROM keeps the length in 16 bits; read it unsigned.
                (*te_rec).teLength as u16 as usize
            }
        }
    }

    /// Check if the text field is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Set the selection range.
    ///
    /// - `start`: Start offset (0-based)
    /// - `end`: End offset (0-based)
    #[inline]
    pub fn set_selection(&self, start: i32, end: i32) {
        if is_live(self.0) { unsafe { sys::TESetSelect(start, end, self.0) } }
    }

    /// Select all text.
    #[inline]
    pub fn select_all(&self) {
        let len = self.len() as i32;
        self.set_selection(0, len);
    }

    /// Get the current selection range.
    ///
    /// Returns `(start, end)` offsets.
    #[inline]
    pub fn selection(&self) -> (i16, i16) {
        unsafe {
            let te_rec = *self.0;
            if te_rec.is_null() {
                (0, 0)
            } else {
                ((*te_rec).selStart, (*te_rec).selEnd)
            }
        }
    }

    /// Check if there is a selection (start != end).
    #[inline]
    pub fn has_selection(&self) -> bool {
        let (start, end) = self.selection();
        start != end
    }

    /// Recalculate line breaks.
    ///
    /// Call this after changing the destination rectangle or text.
    #[inline]
    pub fn cal_text(&self) {
        if is_live(self.0) { unsafe { sys::TECalText(self.0) } }
    }

    /// Configure this TextEdit for single-line input.
    ///
    /// This sets `crOnly` to disable word wrapping and widens the destination
    /// rectangle to allow horizontal scrolling. Call this immediately after
    /// creating the TextEdit.
    ///
    /// After calling this, use `key_filtered()` instead of `key()` to also
    /// filter out Return/Enter key presses.
    pub fn set_single_line(&self) {
        unsafe {
            let te_rec = *self.0;
            if te_rec.is_null() || !is_live(self.0) {
                return;
            }

            // Set crOnly to 1 to disable word wrapping (only wrap at CR)
            (*te_rec).crOnly = 1;

            // Make destRect very wide to allow horizontal scrolling
            // Keep the same top/bottom/left, but extend right edge
            (*te_rec).destRect.right = 10000;

            // Recalculate line breaks with new settings
            sys::TECalText(self.0);
        }
    }

    /// Check if this TextEdit is configured for single-line input.
    #[inline]
    pub fn is_single_line(&self) -> bool {
        unsafe {
            let te_rec = *self.0;
            if te_rec.is_null() {
                false
            } else {
                (*te_rec).crOnly > 0
            }
        }
    }

    /// Enable or disable automatic scrolling.
    ///
    /// When enabled, TextEdit will automatically scroll to keep the insertion
    /// point visible when typing or deleting text.
    ///
    /// This is essential for single-line text fields where the text may
    /// exceed the visible width.
    #[inline]
    pub fn set_auto_view(&self, enable: bool) {
        // The 64K ROM has no TEAutoView (A813): TextEdit does not scroll by itself there.
        if crate::compat::is_64k_rom() {
            return;
        }
        if is_live(self.0) { unsafe { sys::TEAutoView(if enable { 1 } else { 0 }, self.0) } }
    }

    /// Scroll to make the current selection visible.
    ///
    /// Call this after programmatically changing the selection to ensure
    /// the selected text is visible.
    #[inline]
    pub fn scroll_to_selection(&self) {
        if crate::compat::is_64k_rom() {
            return; // no TESelView (A811) on the 64K ROM
        }
        if is_live(self.0) { unsafe { sys::TESelView(self.0) } }
    }

    /// Scroll by a specific pixel amount.
    ///
    /// - `dh`: Horizontal scroll amount (positive = scroll right)
    /// - `dv`: Vertical scroll amount (positive = scroll down)
    ///
    /// This scrolls "pinned" - it won't scroll beyond the text bounds.
    #[inline]
    pub fn scroll(&self, dh: i16, dv: i16) {
        if !is_live(self.0) {
        } else if crate::compat::is_64k_rom() {
            // No TEPinScroll (A812) on the 64K ROM: TEScroll, not pinned.
            unsafe { sys::TEScroll(dh, dv, self.0) };
        } else {
            unsafe { sys::TEPinScroll(dh, dv, self.0) }
        }
    }

    /// Set or clear a TextEdit feature flag.
    ///
    /// Common features:
    /// - `0` (teFAutoScroll): Auto-scroll to keep insertion point visible
    /// - `2` (teFOutlineHilite): Use outline highlighting for inactive selections
    ///
    /// Actions:
    /// - `0`: Clear the flag
    /// - `1`: Set the flag
    /// - `-1`: Test the flag (returns current state)
    #[inline]
    pub fn feature_flag(&self, feature: i16, action: i16) -> i16 {
        if !crate::compat::has_styled_text() || !is_live(self.0) {
            return 0; // TEDispatch (A83D) is not there: no feature flags
        }
        unsafe { sys::TEFeatureFlag(feature, action, self.0) }
    }

    /// Enable auto-scroll feature via TEFeatureFlag.
    ///
    /// This is an alternative to `set_auto_view()` using the feature flag interface.
    #[inline]
    pub fn enable_auto_scroll(&self) {
        // teFAutoScroll = 0, teBitSet = 1
        self.feature_flag(0, 1);
    }

    // ========================================================================
    // Styled TextEdit methods
    // ========================================================================

    /// Apply a style to the current selection.
    ///
    /// - `mode`: Which attributes to apply (use `StyleMode::*` constants)
    /// - `style`: The style to apply
    /// - `redraw`: Whether to redraw immediately
    ///
    /// # Example
    /// ```rust,ignore
    /// // Set bold and italic on selection
    /// let style = TextStyle::new().with_face(FaceStyle::BOLD | FaceStyle::ITALIC);
    /// editor.set_style(StyleMode::FACE, &style, true);
    ///
    /// // Toggle bold (flips the bit)
    /// let style = TextStyle::new().with_face(FaceStyle::BOLD);
    /// editor.set_style(StyleMode::FACE | StyleMode::TOGGLE, &style, true);
    /// ```
    pub fn set_style(&self, mode: StyleMode, style: &TextStyle, redraw: bool) {
        let sys_style = style.to_sys();
        if !crate::compat::has_styled_text() || !is_live(self.0) {
            return; // plain TextEdit only (before System 4.1, and the 64K ROM)
        }
        unsafe {
            sys::TESetStyle(
                mode.to_raw(),
                &sys_style as *const sys::TextStyle as *mut sys::TextStyle,
                if redraw { 1 } else { 0 },
                self.0,
            )
        }
    }

    /// Toggle a face style on the current selection.
    ///
    /// This flips the specified face bits - if bold is on, it turns off; if off, it turns on.
    pub fn toggle_face(&self, face: FaceStyle) {
        let style = TextStyle::new().with_face(face);
        self.set_style(StyleMode::FACE | StyleMode::TOGGLE, &style, true);
    }

    /// Toggle bold on the current selection.
    pub fn toggle_bold(&self) {
        self.toggle_face(FaceStyle::BOLD);
    }

    /// Toggle italic on the current selection.
    pub fn toggle_italic(&self) {
        self.toggle_face(FaceStyle::ITALIC);
    }

    /// Toggle underline on the current selection.
    pub fn toggle_underline(&self) {
        self.toggle_face(FaceStyle::UNDERLINE);
    }

    /// Get the style at the current selection.
    ///
    /// Returns `(continuous, style)` where:
    /// - `continuous` is true if the entire selection has the same style
    /// - `style` is the style (or first style if not continuous)
    pub fn get_style(&self) -> (bool, TextStyle) {
        let mut mode: i16 = StyleMode::ALL.to_raw();
        let mut sys_style = sys::TextStyle::default();
        if !crate::compat::has_styled_text() || !is_live(self.0) {
            return (false, TextStyle::from_sys(sys_style)); // plain TextEdit only
        }
        let continuous = unsafe { sys::TEContinuousStyle(&mut mode, &mut sys_style, self.0) != 0 };
        (continuous, TextStyle::from_sys(sys_style))
    }

    /// Check if the selection has continuous bold styling.
    ///
    /// Returns `Some(true)` if all selected text is bold,
    /// `Some(false)` if all selected text is not bold,
    /// `None` if the selection has mixed styling.
    pub fn is_selection_bold(&self) -> Option<bool> {
        let (continuous, style) = self.get_style();
        if continuous {
            Some(style.is_bold())
        } else {
            None
        }
    }

    /// Check if the selection has continuous italic styling.
    pub fn is_selection_italic(&self) -> Option<bool> {
        let (continuous, style) = self.get_style();
        if continuous {
            Some(style.is_italic())
        } else {
            None
        }
    }

    /// Check if the selection has continuous underline styling.
    pub fn is_selection_underline(&self) -> Option<bool> {
        let (continuous, style) = self.get_style();
        if continuous {
            Some(style.is_underline())
        } else {
            None
        }
    }

    /// Handle keyboard shortcuts for formatting and editing.
    ///
    /// Returns `true` if the key was handled as a shortcut.
    ///
    /// Supported shortcuts:
    /// - Cmd+B: Toggle bold
    /// - Cmd+I: Toggle italic
    /// - Cmd+U: Toggle underline
    /// - Cmd+A: Select all
    /// - Cmd+X: Cut
    /// - Cmd+C: Copy
    /// - Cmd+V: Paste
    pub fn handle_shortcut(&self, event: &KeyEvent) -> bool {
        if !event.modifiers().command() {
            return false;
        }

        match event.char_code() {
            b'b' | b'B' => {
                self.toggle_bold();
                true
            }
            b'i' | b'I' => {
                self.toggle_italic();
                true
            }
            b'u' | b'U' => {
                self.toggle_underline();
                true
            }
            b'a' | b'A' => {
                self.select_all();
                true
            }
            b'x' | b'X' => {
                self.cut();
                true
            }
            b'c' | b'C' => {
                self.copy();
                true
            }
            b'v' | b'V' => {
                self.paste();
                true
            }
            _ => false,
        }
    }
}

// ============================================================================
// TextEditHandle - Ownership token (NOT Copy)
// ============================================================================

/// An ownership handle to a TextEdit record.
///
/// `TextEditHandle` represents ownership of a TextEdit record. It is
/// intentionally NOT `Copy` to enable compile-time safety.
///
/// # Important: Manual Cleanup Required
///
/// Unlike controls, TextEdit records are NOT automatically disposed when
/// their window closes. The `Drop` implementation will call `TEDispose`,
/// but you should be aware of this difference from controls.
///
/// **It can outlive its window**: the text can still be read (to save it, for
/// one), and methods that would draw, change or copy it to the clipboard do
/// nothing. [`is_live`](Self::is_live) asks.
///
/// # Example
///
/// ```rust,ignore
/// struct MyApp {
///     name_field: Option<TextEditHandle>,
/// }
///
/// impl MyApp {
///     fn close_window(&mut self) {
///         // TextEdit will be disposed when dropped
///         self.name_field = None;
///     }
/// }
/// ```
#[derive(Debug)]
#[repr(transparent)]
pub struct TextEditHandle(sys::TEHandle);

impl TextEditHandle {
    /// Create a TextEditHandle from a raw pointer: the handle owns the
    /// record and disposes of it when dropped.
    ///
    /// # Safety
    /// The handle must be a TextEdit record just made by the Toolbox
    /// (`TENew`, `TEStyleNew`) in one of the program's windows (in another
    /// port its methods do nothing), that nothing else owns: every method reads
    /// and changes it, and it is disposed of when the handle is dropped.
    #[inline]
    pub unsafe fn new(handle: sys::TEHandle) -> Self {
        crate::main_thread::assert_main("textedit::TextEditHandle::new");
        Self(handle)
    }

    /// Get the raw TEHandle.
    #[inline]
    pub fn as_raw(&self) -> sys::TEHandle {
        self.0
    }

    /// Get a TextEditId for this handle (for comparison purposes).
    #[inline]
    pub fn id(&self) -> TextEditId<'_> {
        TextEditId(self.0, core::marker::PhantomData)
    }

    // Delegate all operations to TextEditId methods

    /// Process a keyboard event.
    #[inline]
    pub fn key(&self, char_code: u8) {
        self.id().key(char_code)
    }

    /// Process a keyboard event for single-line input.
    ///
    /// See [`TextEditId::key_filtered`] for details.
    #[inline]
    pub fn key_filtered(&self, char_code: u8) -> bool {
        self.id().key_filtered(char_code)
    }

    /// Handle a mouse click.
    #[inline]
    pub fn click(&self, point: Point, extend: bool) {
        self.id().click(point, extend)
    }

    /// Idle processing for cursor blinking.
    #[inline]
    pub fn idle(&self) {
        self.id().idle()
    }

    /// Activate the text field.
    #[inline]
    pub fn activate(&self) {
        self.id().activate()
    }

    /// Deactivate the text field.
    #[inline]
    pub fn deactivate(&self) {
        self.id().deactivate()
    }

    /// Update (redraw) the text field.
    #[inline]
    pub fn update(&self, rect: &Rect) {
        self.id().update(rect)
    }

    /// Cut the selected text.
    #[inline]
    pub fn cut(&self) {
        self.id().cut()
    }

    /// Copy the selected text.
    #[inline]
    pub fn copy(&self) {
        self.id().copy()
    }

    /// Paste from clipboard.
    #[inline]
    pub fn paste(&self) {
        self.id().paste()
    }

    /// Delete the selected text.
    #[inline]
    pub fn delete(&self) {
        self.id().delete()
    }

    /// Set the text content from a MacRoman string.
    ///
    /// See [`TextEditId::set_text`] for details.
    #[inline]
    pub fn set_text(&self, text: &mstr) {
        self.id().set_text(text)
    }

    /// Set the text content from a Pascal string.
    ///
    /// See [`TextEditId::set_text_pstr`] for details.
    #[inline]
    pub fn set_text_pstr(&self, text: &pstr) {
        self.id().set_text_pstr(text)
    }

    /// Set the text content from a MacString.
    ///
    /// See [`TextEditId::set_text_string`] for details.
    #[inline]
    pub fn set_text_string(&self, text: &MacString) {
        self.id().set_text_string(text)
    }

    /// Copy the text content into a buffer.
    #[inline]
    pub fn copy_text(&self, buffer: &mut [u8]) -> usize {
        self.id().copy_text(buffer)
    }

    /// Get a temporary view of the text bytes.
    ///
    /// # Safety
    ///
    /// See [`TextEditId::text_bytes`] for safety requirements.
    pub unsafe fn text_bytes(&self) -> &[u8] {
        // Cannot delegate to id().text_bytes() because it creates a temporary
        let len = self.len();
        if len == 0 {
            return &[];
        }

        let chars_handle = sys::TEGetText(self.0);
        if chars_handle.is_null() {
            return &[];
        }

        let text_ptr = *chars_handle;
        if text_ptr.is_null() {
            return &[];
        }

        core::slice::from_raw_parts(text_ptr as *const u8, len)
    }

    /// Get the text length.
    #[inline]
    pub fn len(&self) -> usize {
        self.id().len()
    }

    /// Check if empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.id().is_empty()
    }

    /// Set the selection range.
    #[inline]
    pub fn set_selection(&self, start: i32, end: i32) {
        self.id().set_selection(start, end)
    }

    /// Select all text.
    #[inline]
    pub fn select_all(&self) {
        self.id().select_all()
    }

    /// Get the current selection range.
    #[inline]
    pub fn selection(&self) -> (i16, i16) {
        self.id().selection()
    }

    /// Check if there is a selection.
    #[inline]
    pub fn has_selection(&self) -> bool {
        self.id().has_selection()
    }

    /// Recalculate line breaks.
    #[inline]
    pub fn cal_text(&self) {
        self.id().cal_text()
    }

    /// Configure this TextEdit for single-line input.
    ///
    /// See [`TextEditId::set_single_line`] for details.
    #[inline]
    pub fn set_single_line(&self) {
        self.id().set_single_line()
    }

    /// Check if this TextEdit is configured for single-line input.
    #[inline]
    pub fn is_single_line(&self) -> bool {
        self.id().is_single_line()
    }

    /// Enable or disable automatic scrolling.
    ///
    /// See [`TextEditId::set_auto_view`] for details.
    #[inline]
    pub fn set_auto_view(&self, enable: bool) {
        self.id().set_auto_view(enable)
    }

    /// Scroll to make the current selection visible.
    ///
    /// See [`TextEditId::scroll_to_selection`] for details.
    #[inline]
    pub fn scroll_to_selection(&self) {
        self.id().scroll_to_selection()
    }

    /// Scroll by a specific pixel amount.
    ///
    /// See [`TextEditId::scroll`] for details.
    #[inline]
    pub fn scroll(&self, dh: i16, dv: i16) {
        self.id().scroll(dh, dv)
    }

    /// Set or clear a TextEdit feature flag.
    ///
    /// See [`TextEditId::feature_flag`] for details.
    #[inline]
    pub fn feature_flag(&self, feature: i16, action: i16) -> i16 {
        self.id().feature_flag(feature, action)
    }

    /// Enable auto-scroll feature.
    ///
    /// See [`TextEditId::enable_auto_scroll`] for details.
    #[inline]
    pub fn enable_auto_scroll(&self) {
        self.id().enable_auto_scroll()
    }

    // ========================================================================
    // Styled TextEdit methods (delegates to TextEditId)
    // ========================================================================

    /// Apply a style to the current selection.
    ///
    /// See [`TextEditId::set_style`] for details.
    #[inline]
    pub fn set_style(&self, mode: StyleMode, style: &TextStyle, redraw: bool) {
        self.id().set_style(mode, style, redraw)
    }

    /// Toggle a face style on the current selection.
    ///
    /// See [`TextEditId::toggle_face`] for details.
    #[inline]
    pub fn toggle_face(&self, face: FaceStyle) {
        self.id().toggle_face(face)
    }

    /// Toggle bold on the current selection.
    #[inline]
    pub fn toggle_bold(&self) {
        self.id().toggle_bold()
    }

    /// Toggle italic on the current selection.
    #[inline]
    pub fn toggle_italic(&self) {
        self.id().toggle_italic()
    }

    /// Toggle underline on the current selection.
    #[inline]
    pub fn toggle_underline(&self) {
        self.id().toggle_underline()
    }

    /// Get the style at the current selection.
    ///
    /// See [`TextEditId::get_style`] for details.
    #[inline]
    pub fn get_style(&self) -> (bool, TextStyle) {
        self.id().get_style()
    }

    /// Check if the selection has continuous bold styling.
    ///
    /// See [`TextEditId::is_selection_bold`] for details.
    #[inline]
    pub fn is_selection_bold(&self) -> Option<bool> {
        self.id().is_selection_bold()
    }

    /// Check if the selection has continuous italic styling.
    #[inline]
    pub fn is_selection_italic(&self) -> Option<bool> {
        self.id().is_selection_italic()
    }

    /// Check if the selection has continuous underline styling.
    #[inline]
    pub fn is_selection_underline(&self) -> Option<bool> {
        self.id().is_selection_underline()
    }

    /// Handle keyboard shortcuts for formatting and editing.
    ///
    /// See [`TextEditId::handle_shortcut`] for details.
    #[inline]
    pub fn handle_shortcut(&self, event: &KeyEvent) -> bool {
        self.id().handle_shortcut(event)
    }

    /// Dispose the TextEdit record manually.
    ///
    /// After calling this, the handle is invalid. Normally you don't
    /// need to call this - just let the handle drop.
    #[inline]
    pub fn dispose(self) {
        // Drop will handle cleanup
    }
}

impl Drop for TextEditHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            styled::hooks::forget(self.0);
            unsafe { sys::TEDispose(self.0) }
        }
    }
}

// PartialEq implementations for TextEditHandle <-> TextEditId comparison
impl PartialEq<TextEditId<'_>> for TextEditHandle {
    fn eq(&self, other: &TextEditId<'_>) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<TextEditHandle> for TextEditId<'_> {
    fn eq(&self, other: &TextEditHandle) -> bool {
        self.0 == other.0
    }
}

impl PartialEq<TextEditId<'_>> for Option<TextEditHandle> {
    fn eq(&self, other: &TextEditId<'_>) -> bool {
        match self {
            Some(handle) => handle.0 == other.0,
            None => false,
        }
    }
}

impl PartialEq<Option<TextEditHandle>> for TextEditId<'_> {
    fn eq(&self, other: &Option<TextEditHandle>) -> bool {
        match other {
            Some(handle) => self.0 == handle.0,
            None => false,
        }
    }
}

// ============================================================================
// TextEdit trait
// ============================================================================

/// Trait for types that can provide TextEdit operations.
pub trait TextEdit {
    /// Get the raw system TEHandle.
    fn as_raw(&self) -> sys::TEHandle;
}

impl TextEdit for TextEditHandle {
    fn as_raw(&self) -> sys::TEHandle {
        self.0
    }
}

impl TextEdit for TextEditId<'_> {
    fn as_raw(&self) -> sys::TEHandle {
        self.0
    }
}

impl TextEdit for &TextEditHandle {
    fn as_raw(&self) -> sys::TEHandle {
        self.0
    }
}

impl TextEdit for &TextEditId<'_> {
    fn as_raw(&self) -> sys::TEHandle {
        self.0
    }
}

// ============================================================================
// Inserting text
// ============================================================================

// In a module of their own: an `impl` written straight in this module would
// come before the impls that macros and derives make in the order the
// compiler numbers them, and change their symbols in every program (a no_std
// program's binary must not change).
mod interop_impls {
    use super::*;

    /// The most text a TextEdit record holds, in bytes.
    pub const MAX_TEXT_LEN: usize = 32_767;

    /// `TEInsert`: `text` at the insertion point, unless the record would then
    /// hold more than [`MAX_TEXT_LEN`] bytes (then nothing, and `false`).
    ///
    /// TextEdit reports no error when the heap has no room for the text, and
    /// on the Macintosh 128K it then loses text it had. So the room is
    /// checked first: a block the size of the text after the insertion
    /// (plus some for TextEdit's line starts) must be possible, else nothing
    /// is inserted and the result is `false`. `false` also when TextEdit
    /// inserted less than all of it.
    #[inline]
    fn insert_text(te: sys::TEHandle, text: &mstr) -> bool {
        let bytes = text.as_bytes();
        let len = te_len(te);
        if len + bytes.len() > MAX_TEXT_LEN || !is_live(te) {
            return false;
        }
        unsafe {
            let rec = *te;
            if !rec.is_null() {
                let have = sys::GetHandleSize((*rec).hText as sys::Handle).max(0) as usize;
                if !te_room(have + bytes.len()) {
                    return false;
                }
            }
            sys::TEInsert(bytes.as_ptr() as sys::Ptr, bytes.len() as i32, te);
        }
        te_len(te) == len + bytes.len()
    }

    impl TextEditId<'_> {
        /// Inserts `text` (Mac OS Roman) at the insertion point, replacing
        /// nothing; `false`, and nothing inserted, when the record would then
        /// hold more than [`MAX_TEXT_LEN`] bytes. Text from Rust becomes Mac OS
        /// Roman first, on the main thread: `strings::to_macroman(text)` (feature
        /// `std`) or `MacString::try_from(text)`.
        #[inline]
        pub fn insert(&self, text: &mstr) -> bool {
            insert_text(self.0, text)
        }
    }

    impl TextEditHandle {
        /// Inserts `text` (Mac OS Roman) at the insertion point, replacing
        /// nothing; `false`, and nothing inserted, when the record would then
        /// hold more than [`MAX_TEXT_LEN`] bytes. Text from Rust becomes Mac OS
        /// Roman first, on the main thread: `strings::to_macroman(text)` (feature
        /// `std`) or `MacString::try_from(text)`.
        #[inline]
        pub fn insert(&self, text: &mstr) -> bool {
            insert_text(self.0, text)
        }
    }
}

pub use interop_impls::MAX_TEXT_LEN;

// ============================================================================
// Making a TextEdit record without the app framework (at the end).
// ============================================================================

mod create_impls {
    use super::*;

    impl TextEditHandle {
        /// A new plain TextEdit record in `window` (`TENew`), showing
        /// `view` and wrapping text to `dest` (often the same rectangle).
        /// The window's port is made current. `None` when there is no
        /// memory for it.
        #[inline]
        pub fn create(window: &impl crate::windows::Window, dest: &Rect, view: &Rect) -> Option<TextEditHandle> {
            crate::main_thread::assert_main("textedit::TextEditHandle::create");
            if !crate::mem::has_room_for_text_edit() {
                return None;
            }
            let handle = unsafe {
                sys::SetPort(window.as_ptr());
                sys::TENew(&dest.0, &view.0)
            };
            if handle.is_null() {
                None
            } else {
                Some(TextEditHandle(handle))
            }
        }
    }
}

// ============================================================================
// The 32,767-byte limit (free functions: see the note on `interop_impls`)
// ============================================================================

/// The record's text length in bytes (TextEdit keeps it in 16 bits).
#[inline]
fn te_len(te: sys::TEHandle) -> usize {
    unsafe {
        let rec = *te;
        if rec.is_null() { 0 } else { (*rec).teLength as u16 as usize }
    }
}

/// Whether replacing the selection by `adding` bytes keeps the record within
/// [`MAX_TEXT_LEN`].
#[inline]
fn text_fits(te: sys::TEHandle, adding: usize) -> bool {
    let selected = unsafe {
        let rec = *te;
        if rec.is_null() {
            0
        } else {
            ((*rec).selEnd as u16).saturating_sub((*rec).selStart as u16) as usize
        }
    };
    let after = te_len(te) - selected.min(te_len(te)) + adding;
    after <= MAX_TEXT_LEN && (adding == 0 || te_room(after))
}

/// Whether TextEdit can have a block for `bytes` of text now (its text
/// handle grows to that; 512 more for its line starts): a trial block of the
/// program's (`mem::program_alloc`: refused in the low-space state, never
/// the memory reserve), given back at once. TextEdit does not check its own
/// allocations, and on the 128K it loses text when one fails.
#[inline]
fn te_room(bytes: usize) -> bool {
    crate::mem::program_alloc(false, || unsafe {
        let probe = sys::NewHandle((bytes + 512) as sys::Size);
        if probe.is_null() {
            false
        } else {
            sys::DisposeHandle(probe);
            true
        }
    })
}

/// The selection's length in bytes.
#[inline]
fn selection_len(te: sys::TEHandle) -> usize {
    unsafe {
        let rec = *te;
        if rec.is_null() { 0 } else { ((*rec).selEnd as u16).saturating_sub((*rec).selStart as u16) as usize }
    }
}

/// Whether `TEKey` with this character keeps the record within
/// [`MAX_TEXT_LEN`]: backspace and the arrow keys never add text.
#[inline]
fn key_fits(te: sys::TEHandle, char_code: u8) -> bool {
    matches!(char_code, 0x08 | 0x1C..=0x1F) || text_fits(te, 1)
}

// ============================================================================
// What a document window needs: the text by reference, a new size, the
// numbers of a scroll bar, and the clipboard other programs see. (At the
// end: see the crate's note on panic locations.)
// ============================================================================

mod document_impls {
    use super::*;
    use crate::error::{OsError, OsResult};

    impl TextEditHandle {
        /// Lend the text (MacRoman bytes, lines ended by Return) to `f`,
        /// without a copy. The block is locked meanwhile, and its state put
        /// back afterwards. It takes `&mut self`, so `f` cannot reach this
        /// record and change the text it is reading.
        pub fn with_text<R>(&mut self, f: impl FnOnce(&[u8]) -> R) -> R {
            struct Restore(sys::Handle, i8);
            impl Drop for Restore {
                fn drop(&mut self) {
                    // Safety: the record's text handle, which outlives the call.
                    unsafe { crate::compat::h_set_state(self.0, self.1) }
                }
            }

            let len = self.len();
            // Safety: the record is live, and only it owns the text handle.
            let text = unsafe { sys::TEGetText(self.as_raw()) } as sys::Handle;
            if len == 0 || text.is_null() {
                return f(&[]);
            }
            // Safety: a live handle of at least `len` bytes, locked until
            // `_restore` drops, after `f` has returned (or unwound).
            unsafe {
                let _restore = Restore(text, crate::compat::h_get_state(text));
                sys::HLock(text);
                f(core::slice::from_raw_parts(*text as *const u8, len))
            }
        }

        /// Give the record a new place in its window, after the window's
        /// size changed: text shows in `view` and wraps to its width. The
        /// scroll position is kept, or moved back when the text has become
        /// too short for it. Draws nothing: invalidate the window, or call
        /// [`update`](Self::update).
        pub fn set_view(&self, view: &Rect) {
            let offset = self.scroll_offset();
            // Safety: the live record; no call moves memory between the
            // dereference and the writes.
            unsafe {
                let rec = *self.as_raw();
                (*rec).viewRect = view.0;
                (*rec).destRect = view.0;
            }
            self.cal_text();
            let offset = offset.min(self.max_scroll_offset());
            // Safety: as above.
            unsafe {
                let rec = *self.as_raw();
                (*rec).destRect.top = (*rec).destRect.top.wrapping_sub(offset);
                (*rec).destRect.bottom = (*rec).destRect.bottom.wrapping_sub(offset);
            }
        }

        /// The number of lines, as wrapped; an empty line after a final
        /// Return counts.
        pub fn line_count(&self) -> i16 {
            let len = self.len();
            let ends_in_return = len > 0
                // Safety: the live record's text, `len` bytes long, read at once.
                && unsafe { *(*(sys::TEGetText(self.as_raw())) as *const u8).add(len - 1) == 0x0D };
            let lines = unsafe { (**self.as_raw()).nLines };
            lines.saturating_add(ends_in_return as i16).max(1)
        }

        /// The height of a line in pixels. (In a record with styles, whose
        /// lines differ, 0 or less.)
        #[inline]
        pub fn line_height(&self) -> i16 {
            unsafe { (**self.as_raw()).lineHeight }
        }

        /// How far the text is scrolled up, in pixels: 0 at the top.
        #[inline]
        pub fn scroll_offset(&self) -> i16 {
            unsafe {
                let rec = *self.as_raw();
                (*rec).viewRect.top.wrapping_sub((*rec).destRect.top)
            }
        }

        /// The offset at which the last line is at the bottom of the view:
        /// 0 when all of the text fits. With a plain record's one line
        /// height; saturates at `i16::MAX`, QuickDraw's limit.
        pub fn max_scroll_offset(&self) -> i16 {
            let height = unsafe {
                let rec = *self.as_raw();
                (*rec).viewRect.bottom as i32 - (*rec).viewRect.top as i32
            };
            let text = self.line_count() as i32 * self.line_height().max(0) as i32;
            (text - height).clamp(0, i16::MAX as i32) as i16
        }
    }

    /// Put what was last cut or copied on the clipboard that other programs
    /// see (`ZeroScrap`, `TEToScrap`). TextEdit keeps a scrap of its own;
    /// call this after [`TextEditHandle::cut`] and
    /// [`copy`](TextEditHandle::copy).
    pub fn scrap_to_desk() -> OsResult<()> {
        crate::main_thread::assert_main("textedit::scrap_to_desk");
        // Safety: both calls only read and write the two scraps.
        let zeroed = unsafe { sys::ZeroScrap() };
        if zeroed != 0 {
            return Err(OsError(zeroed as i16));
        }
        OsError::check(unsafe { sys::TEToScrap() })
    }

    /// Fetch text that another program put on the clipboard, for
    /// [`TextEditHandle::paste`] (`TEFromScrap`). Call it when the program
    /// starts and on every resume event. An error when the clipboard holds
    /// no text; what TextEdit had is then kept.
    pub fn scrap_from_desk() -> OsResult<()> {
        crate::main_thread::assert_main("textedit::scrap_from_desk");
        // Safety: the call only reads the desk scrap and writes TextEdit's.
        OsError::check(unsafe { sys::TEFromScrap() })
    }
}

pub use document_impls::{scrap_from_desk, scrap_to_desk};

// ============================================================================
// A record whose window has been closed (at the end, for the same reason).
// ============================================================================

/// Whether the window a record draws in (its `inPort`) is still open. Closing
/// a window does not dispose of its TextEdit records, so a [`TextEditHandle`]
/// can outlive it, and its `inPort` then points at memory the program may
/// have given to something else: TextEdit must not be called with it. The
/// record and its text are blocks of their own: they stay readable, and
/// `TEDispose` releases them.
#[inline]
fn is_live(te: sys::TEHandle) -> bool {
    // Safety: a live record (the types' invariant). The port is only compared.
    let port = unsafe {
        let rec = *te;
        if rec.is_null() {
            return false;
        }
        (*rec).inPort
    };
    crate::windows::is_open(port as sys::WindowRef)
}

mod live_impls {
    use super::*;

    impl TextEditId<'_> {
        /// True while the window the record is in is open. Once it is
        /// closed, methods that would draw or change the text, or put it on
        /// the clipboard, do nothing (one that says whether it did gives
        /// `false`); the text can still be read.
        #[inline]
        pub fn is_live(&self) -> bool {
            is_live(self.0)
        }
    }

    impl TextEditHandle {
        /// True while the window the record is in is open (see
        /// [`TextEditId::is_live`]).
        #[inline]
        pub fn is_live(&self) -> bool {
            is_live(self.as_raw())
        }
    }
}

/// For `GraphicsPen::text_face`, which takes QuickDraw's bits.
impl From<FaceStyle> for u8 {
    #[inline]
    fn from(face: FaceStyle) -> u8 {
        face.to_raw()
    }
}

// Text with styles, and gaps between its lines (at the end)
mod styled;
pub use styled::{Fold, Gap, LineBox, StyleRun};
