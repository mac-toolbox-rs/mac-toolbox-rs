//! Resource data types for Classic Mac OS.
//!
//! These types represent the data structures used to define resources
//! at compile time. They are used by the declarative macros and then
//! serialized to Rez format by the proc macro.

// ============================================================================
// Common Types
// ============================================================================

/// A rectangle in screen coordinates.
///
/// Used for window bounds, dialog item bounds, etc.
/// Coordinates are in the order: top, left, bottom, right.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub top: i16,
    pub left: i16,
    pub bottom: i16,
    pub right: i16,
}

impl Rect {
    /// Create a new rectangle.
    #[inline]
    pub const fn new(top: i16, left: i16, bottom: i16, right: i16) -> Self {
        Self { top, left, bottom, right }
    }

    /// Create a rectangle from an array [top, left, bottom, right].
    #[inline]
    pub const fn from_array(arr: [i16; 4]) -> Self {
        Self {
            top: arr[0],
            left: arr[1],
            bottom: arr[2],
            right: arr[3],
        }
    }

    /// Get the width of the rectangle.
    #[inline]
    pub const fn width(&self) -> i16 {
        self.right - self.left
    }

    /// Get the height of the rectangle.
    #[inline]
    pub const fn height(&self) -> i16 {
        self.bottom - self.top
    }
}

/// Text style flags for menu items and other text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextStyle(pub u8);

impl TextStyle {
    pub const PLAIN: Self = Self(0);
    pub const BOLD: Self = Self(1);
    pub const ITALIC: Self = Self(2);
    pub const UNDERLINE: Self = Self(4);
    pub const OUTLINE: Self = Self(8);
    pub const SHADOW: Self = Self(16);
    pub const CONDENSE: Self = Self(32);
    pub const EXTEND: Self = Self(64);

    /// Combine multiple styles.
    #[inline]
    pub const fn combine(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

// ============================================================================
// Menu Resources
// ============================================================================

/// Menu resource data.
///
/// Represents a single menu with its title and items.
#[derive(Debug, Clone)]
pub struct MenuResource {
    /// Menu title (shown in menu bar).
    pub title: &'static str,
    /// Menu items.
    pub items: &'static [MenuItem],
    /// Enable flags (bit 0 = menu enabled, bits 1-31 = items 1-31).
    /// Default is all enabled (0x7FFFFFFF).
    pub enabled_mask: u32,
}

/// A single menu item.
#[derive(Debug, Clone)]
pub struct MenuItem {
    /// Item text. Use "-" for a separator.
    pub text: &'static str,
    /// Icon number (0 for none).
    pub icon: u8,
    /// Keyboard equivalent character (e.g., 'N' for Cmd-N).
    pub cmd_key: Option<char>,
    /// Marking character (check mark, etc.).
    pub mark: Option<char>,
    /// Text style.
    pub style: TextStyle,
    /// Submenu resource ID (0 for none, creates hierarchical menu).
    pub submenu: i16,
}

impl MenuItem {
    /// Create a separator item.
    pub const SEPARATOR: Self = Self {
        text: "-",
        icon: 0,
        cmd_key: None,
        mark: None,
        style: TextStyle::PLAIN,
        submenu: 0,
    };
}

/// Menu bar resource data.
///
/// A list of menu resource IDs that form the menu bar.
#[derive(Debug, Clone)]
pub struct MenuBarResource {
    /// Menu IDs in order (left to right).
    pub menus: &'static [i16],
}

// ============================================================================
// Window Resources
// ============================================================================

/// Window procedure IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum WindowProc {
    /// Standard document window with grow box.
    Document = 0,
    /// Dialog box (modal, no title bar drag).
    DBox = 1,
    /// Plain dialog with shadow.
    PlainDBox = 2,
    /// Alert box (thicker border).
    AltDBox = 3,
    /// Document window without grow box.
    NoGrowDoc = 4,
    /// Movable modal dialog.
    MovableDBox = 5,
    /// Document with zoom box.
    ZoomDoc = 8,
    /// Zoomable document without grow box.
    ZoomNoGrow = 12,
    /// Rounded corner window.
    RDoc = 16,
}

/// Window resource data.
#[derive(Debug, Clone)]
pub struct WindowResource {
    /// Window bounds in global coordinates.
    pub bounds: Rect,
    /// Window title.
    pub title: &'static str,
    /// Window definition procedure.
    pub proc_id: WindowProc,
    /// Initially visible.
    pub visible: bool,
    /// Has close box.
    pub go_away: bool,
    /// Reference constant (user data).
    pub ref_con: i32,
}

// ============================================================================
// Dialog Resources
// ============================================================================

/// Dialog resource data (DLOG).
#[derive(Debug, Clone)]
pub struct DialogResource {
    /// Dialog bounds in global coordinates.
    pub bounds: Rect,
    /// Dialog title (may be empty for alerts).
    pub title: &'static str,
    /// Window definition procedure.
    pub proc_id: i16,
    /// Initially visible.
    pub visible: bool,
    /// Has close box.
    pub go_away: bool,
    /// Associated DITL resource ID.
    pub ditl_id: i16,
    /// Reference constant.
    pub ref_con: i32,
}

/// Alert resource data (ALRT).
#[derive(Debug, Clone)]
pub struct AlertResource {
    /// Alert bounds in global coordinates.
    pub bounds: Rect,
    /// Associated DITL resource ID.
    pub ditl_id: i16,
    /// Stage configuration (how alert behaves on repeated calls).
    pub stages: AlertStages,
}

/// Alert stage configuration.
///
/// Controls how an alert behaves across multiple invocations.
/// Each stage can have different sound and button highlighting.
#[derive(Debug, Clone, Copy, Default)]
pub struct AlertStages {
    pub stage1: AlertStage,
    pub stage2: AlertStage,
    pub stage3: AlertStage,
    pub stage4: AlertStage,
}

impl AlertStages {
    /// Default stages: all the same, no sound, default button highlighted.
    pub const DEFAULT: Self = Self {
        stage1: AlertStage::DEFAULT,
        stage2: AlertStage::DEFAULT,
        stage3: AlertStage::DEFAULT,
        stage4: AlertStage::DEFAULT,
    };

    /// Encode stages into the 16-bit format used in resources.
    pub const fn encode(&self) -> u16 {
        (self.stage1.encode() as u16)
            | ((self.stage2.encode() as u16) << 4)
            | ((self.stage3.encode() as u16) << 8)
            | ((self.stage4.encode() as u16) << 12)
    }
}

/// Single alert stage configuration.
#[derive(Debug, Clone, Copy, Default)]
pub struct AlertStage {
    /// Sound number (0-3, 0 = no sound).
    pub sound: u8,
    /// Draw default button outline.
    pub default_button: bool,
}

impl AlertStage {
    /// Default: no sound, highlight default button.
    pub const DEFAULT: Self = Self {
        sound: 0,
        default_button: true,
    };

    /// Encode into 4-bit nibble.
    pub const fn encode(&self) -> u8 {
        (self.sound & 0x03) | if self.default_button { 0x04 } else { 0 }
    }
}

/// Dialog item list (DITL).
#[derive(Debug, Clone)]
pub struct DialogItemList {
    /// Dialog items.
    pub items: &'static [DialogItem],
}

/// Dialog item types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DialogItemType {
    /// User-defined item.
    UserItem = 0,
    /// Push button.
    Button = 4,
    /// Check box.
    CheckBox = 5,
    /// Radio button.
    RadioButton = 6,
    /// Control from resource.
    Control = 7,
    /// Static (non-editable) text.
    StaticText = 8,
    /// Editable text field.
    EditText = 16,
    /// Icon.
    Icon = 32,
    /// Picture.
    Picture = 64,
}

/// A single dialog item.
#[derive(Debug, Clone)]
pub enum DialogItem {
    /// Push button.
    Button {
        bounds: Rect,
        title: &'static str,
        enabled: bool,
    },
    /// Check box.
    CheckBox {
        bounds: Rect,
        title: &'static str,
        enabled: bool,
    },
    /// Radio button.
    RadioButton {
        bounds: Rect,
        title: &'static str,
        enabled: bool,
    },
    /// Static text (label).
    StaticText {
        bounds: Rect,
        text: &'static str,
    },
    /// Editable text field.
    EditText {
        bounds: Rect,
        text: &'static str,
    },
    /// Icon item.
    Icon {
        bounds: Rect,
        icon_id: i16,
        enabled: bool,
    },
    /// Picture item.
    Picture {
        bounds: Rect,
        pict_id: i16,
        enabled: bool,
    },
    /// User-defined item (for custom drawing).
    UserItem {
        bounds: Rect,
        enabled: bool,
    },
    /// Control from resource.
    Control {
        bounds: Rect,
        control_id: i16,
        enabled: bool,
    },
}

// ============================================================================
// String Resources
// ============================================================================

/// String list resource (STR#).
#[derive(Debug, Clone)]
pub struct StringListResource {
    /// Strings in the list.
    pub strings: &'static [&'static str],
}

// ============================================================================
// Version Resources
// ============================================================================

/// Development stage for version resources.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ReleaseStage {
    /// Development (pre-alpha).
    Development = 0x20,
    /// Alpha release.
    Alpha = 0x40,
    /// Beta release.
    Beta = 0x60,
    /// Final (release) version.
    Release = 0x80,
}

/// Version resource (vers).
#[derive(Debug, Clone)]
pub struct VersionResource {
    /// Major version number (0-99).
    pub major: u8,
    /// Minor version number (0-9, first digit after decimal).
    pub minor: u8,
    /// Bug fix version (0-9, second digit after decimal).
    pub patch: u8,
    /// Release stage.
    pub stage: ReleaseStage,
    /// Non-release version number (for pre-release builds).
    pub non_release: u8,
    /// Region code (0 = USA).
    pub region: u16,
    /// Short version string (e.g., "1.0").
    pub short_string: &'static str,
    /// Long version string (e.g., "1.0, Copyright 2024").
    pub long_string: &'static str,
}

// ============================================================================
// Icon Resources
// ============================================================================

/// 32x32 1-bit icon (ICON).
#[derive(Debug, Clone)]
pub struct IconResource {
    /// 32 rows of 32 pixels (1 bit each, MSB first).
    pub data: [u32; 32],
}

/// 32x32 icon with mask (ICN#).
#[derive(Debug, Clone)]
pub struct IconMaskResource {
    /// Icon data: 32 rows of 32 pixels.
    pub icon: [u32; 32],
    /// Mask data: 32 rows of 32 pixels.
    pub mask: [u32; 32],
}

/// 32x32 8-bit color icon (icl8).
#[derive(Debug, Clone)]
pub struct IconColor8Resource {
    /// 32x32 palette indices.
    pub data: [[u8; 32]; 32],
}

/// 16x16 small icon with mask (ics#).
#[derive(Debug, Clone)]
pub struct SmallIconResource {
    /// Icon data: 16 rows of 16 pixels.
    pub icon: [u16; 16],
    /// Mask data: 16 rows of 16 pixels.
    pub mask: [u16; 16],
}

/// 32x32 4-bit color icon (icl4).
#[derive(Debug, Clone)]
pub struct IconColor4Resource {
    /// 32 rows of 32 palette indices, two in a byte.
    pub data: [[u8; 16]; 32],
}

/// 16x16 8-bit color icon (ics8).
#[derive(Debug, Clone)]
pub struct SmallIconColor8Resource {
    /// 16x16 palette indices.
    pub data: [[u8; 16]; 16],
}

/// 16x16 4-bit color icon (ics4).
#[derive(Debug, Clone)]
pub struct SmallIconColor4Resource {
    /// 16 rows of 16 palette indices, two in a byte.
    pub data: [[u8; 8]; 16],
}

/// What the Finder needs to show a program's icons (BNDL): its creator code,
/// and the icons of the program and of its documents.
///
/// ```rust,ignore
/// #[resource(ICNn, id = 128)]
/// const PROGRAM: IconMaskResource = include_bytes!("program.icn");
/// #[resource(ICNn, id = 129)]
/// const DOCUMENT: IconMaskResource = include_bytes!("document.icn");
///
/// #[resource(BNDL, id = 128)]
/// const BUNDLE: BundleResource = BundleResource {
///     signature: "MyAp", // --mac-creator
///     about: "My Application 1.0",
///     files: [("APPL", PROGRAM), ("MyDo", DOCUMENT)],
/// };
/// ```
///
/// The `FREF` resources (from the bundle's own ID on) and the signature
/// resource (type `MyAp`, ID 0) are made with it. The Finder uses the color
/// icons with the same IDs as the `ICN#`s. It looks at a bundle only when the
/// file's "has bundle" flag is set.
#[derive(Debug, Clone)]
pub struct BundleResource<const FILES: usize> {
    /// The program's creator code: 4 characters.
    pub signature: &'static str,
    /// What the Finder of old Systems shows with Get Info.
    pub about: &'static str,
    /// A file type and its icon, for each kind of file: the constant of an
    /// `ICNn` resource, or its ID.
    pub files: [(&'static str, crate::id::ResourceId<crate::id::IconMask>); FILES],
}

// ============================================================================
// Control Resources
// ============================================================================

/// Control resource data (CNTL).
///
/// Represents a control template for use with `GetNewControl`.
/// This is primarily used for popup menu controls, which require
/// resource-based creation rather than `NewControl`.
#[derive(Debug, Clone)]
pub struct ControlResource {
    /// Control bounds in local window coordinates.
    pub bounds: Rect,
    /// Initial value (for popup = initially selected menu item, 1-based).
    pub value: i16,
    /// Initially visible.
    pub visible: bool,
    /// Maximum value (for popup = title width in pixels, 0 = variable).
    pub max: i16,
    /// Minimum value (for popup = menu resource ID).
    pub min: i16,
    /// Control procedure ID (e.g., 1008 for popup menu).
    pub proc_id: i16,
    /// Reference constant (for popup = (menuID << 16) | flags).
    pub ref_con: i32,
    /// Control title.
    pub title: &'static str,
}
