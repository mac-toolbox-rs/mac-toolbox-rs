//! The layout of each resource type the macros can make.
//!
//! Every macro encodes through this module, so a layout is right or wrong in
//! one place. The layouts are Apple's Rez templates (`Types.r` and the files
//! it includes, Universal Interfaces 3.4), and the tests at the end compare
//! each one with bytes that Apple's `Rez` made from the same definition.
//! `tools/check-resources.py` checks a built application the same way.
//!
//! Numbers are big-endian. A `Rect` is top, left, bottom, right. Text is
//! MacRoman (`crate::macroman`); a string is a length byte and at most 255
//! characters.

use crate::macroman;

/// top, left, bottom, right
pub type Rect = [i16; 4];

fn word(out: &mut Vec<u8>, value: i16) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn rect(out: &mut Vec<u8>, r: Rect) {
    for v in r {
        word(out, v);
    }
}

/// A Pascal string: a length byte, then the characters.
fn pstring(out: &mut Vec<u8>, text: &str, what: &str) -> Result<(), String> {
    let bytes = macroman::encode(text)?;
    if bytes.len() > 255 {
        return Err(format!(
            "{} is {} characters; a resource string holds 255 at most",
            what,
            bytes.len()
        ));
    }
    out.push(bytes.len() as u8);
    out.extend_from_slice(&bytes);
    Ok(())
}

/// One character as a MacRoman byte (a command key, a mark).
fn character(c: char, what: &str) -> Result<u8, String> {
    macroman::char_to_macroman(c)
        .ok_or_else(|| format!("{} {:?} is not in the Mac's character set (MacRoman)", what, c))
}

/// Pad to an even length (Rez's `align word`).
fn align(out: &mut Vec<u8>) {
    if out.len() % 2 == 1 {
        out.push(0);
    }
}

// ----------------------------------------------------------------------------
// MENU, MBAR
// ----------------------------------------------------------------------------

/// One item of a menu.
#[derive(Clone, Debug, Default)]
pub struct MenuItem {
    /// The item's text. `-` makes a dividing line.
    pub text: String,
    /// The icon's number (resource ID 256 + number), or 0.
    pub icon: u8,
    /// The Command key equivalent.
    pub key: Option<char>,
    /// The mark beside the item.
    pub mark: Option<char>,
    /// QuickDraw style bits (bold 1, italic 2, underline 4, ...).
    pub style: u8,
    /// The menu ID of the item's submenu, 1 to 255, or 0. A submenu takes
    /// the place of the key and the mark.
    pub submenu: i16,
    /// False makes the item dimmed. A dividing line is always dimmed.
    pub disabled: bool,
}

impl MenuItem {
    pub fn text(text: &str) -> Self {
        MenuItem { text: text.to_string(), ..Default::default() }
    }

    pub fn separator() -> Self {
        Self::text("-")
    }

    fn is_divider(&self) -> bool {
        self.text.starts_with('-')
    }
}

/// A `MENU` resource.
///
/// The flags word has bit 0 for the menu and bit n for item n (items past 31
/// are always enabled). Dividing lines are disabled, so they cannot be
/// chosen. An item with empty text cannot be stored: an empty string is what
/// ends the list. The macros use one as the last item of the Apple menu, to
/// stand for the desk accessories the program appends, and it is left out.
pub fn menu(id: i16, title: &str, items: &[MenuItem]) -> Result<Vec<u8>, String> {
    let items = match items.iter().position(|i| i.text.is_empty()) {
        Some(n) if n + 1 == items.len() => &items[..n],
        Some(n) => {
            return Err(format!(
                "menu item {} has no text; only the last item may be empty (a placeholder for items added when the program runs)",
                n + 1
            ))
        }
        None => items,
    };
    let mut flags: u32 = 0xFFFF_FFFF;
    for (n, item) in items.iter().enumerate() {
        if n < 31 && (item.disabled || item.is_divider()) {
            flags &= !(1 << (n + 1));
        }
    }

    let mut out = Vec::new();
    word(&mut out, id);
    out.extend_from_slice(&[0; 4]); // width and height: the Menu Manager's
    word(&mut out, 0); // the standard menu definition procedure
    word(&mut out, 0);
    out.extend_from_slice(&flags.to_be_bytes());
    pstring(&mut out, title, "the menu's title")?;
    for item in items {
        pstring(&mut out, &item.text, "a menu item")?;
        out.push(item.icon);
        if item.submenu != 0 {
            if !(1..=255).contains(&item.submenu) {
                return Err(format!("submenu ID {} is not in 1 to 255", item.submenu));
            }
            out.push(0x1B);
            out.push(item.submenu as u8);
        } else {
            out.push(match item.key {
                Some(c) => character(c, "the command key")?,
                None => 0,
            });
            out.push(match item.mark {
                Some(c) => character(c, "the mark")?,
                None => 0,
            });
        }
        out.push(item.style & 0x7F);
    }
    out.push(0);
    Ok(out)
}

/// An `MBAR` resource: the IDs of the menus in the menu bar.
pub fn mbar(menus: &[i16]) -> Vec<u8> {
    let mut out = Vec::new();
    word(&mut out, menus.len() as i16);
    for &id in menus {
        word(&mut out, id);
    }
    out
}

// ----------------------------------------------------------------------------
// WIND, DLOG, ALRT
// ----------------------------------------------------------------------------

/// Where System 7 and later put a window, dialog or alert (older systems use
/// the rectangle).
pub mod position {
    pub const NO_AUTO_CENTER: u16 = 0x0000;
    pub const CENTER_MAIN_SCREEN: u16 = 0x280A;
    pub const ALERT_POSITION_MAIN_SCREEN: u16 = 0x300A;
    pub const STAGGER_MAIN_SCREEN: u16 = 0x380A;
    pub const CENTER_PARENT_WINDOW: u16 = 0xA80A;
    pub const ALERT_POSITION_PARENT_WINDOW: u16 = 0xB00A;
    pub const STAGGER_PARENT_WINDOW: u16 = 0xB80A;
    pub const CENTER_PARENT_WINDOW_SCREEN: u16 = 0x680A;
    pub const ALERT_POSITION_PARENT_WINDOW_SCREEN: u16 = 0x700A;
    pub const STAGGER_PARENT_WINDOW_SCREEN: u16 = 0x780A;

    /// A position by the name the macros use (`CenterMainScreen`).
    pub fn by_name(name: &str) -> Option<u16> {
        Some(match name {
            "NoAutoCenter" => NO_AUTO_CENTER,
            "CenterMainScreen" => CENTER_MAIN_SCREEN,
            "AlertPositionMainScreen" => ALERT_POSITION_MAIN_SCREEN,
            "StaggerMainScreen" => STAGGER_MAIN_SCREEN,
            "CenterParentWindow" => CENTER_PARENT_WINDOW,
            "AlertPositionParentWindow" => ALERT_POSITION_PARENT_WINDOW,
            "StaggerParentWindow" => STAGGER_PARENT_WINDOW,
            "CenterParentWindowScreen" => CENTER_PARENT_WINDOW_SCREEN,
            "AlertPositionParentWindowScreen" => ALERT_POSITION_PARENT_WINDOW_SCREEN,
            "StaggerParentWindowScreen" => STAGGER_PARENT_WINDOW_SCREEN,
            _ => return None,
        })
    }
}

/// A window definition ID by the name the macros use (`ZoomDoc`).
pub fn window_proc_by_name(name: &str) -> Option<i16> {
    Some(match name {
        "Document" => 0,
        "DBox" => 1,
        "PlainDBox" => 2,
        "AltDBox" => 3,
        "NoGrowDoc" => 4,
        "MovableDBox" => 5,
        "ZoomDoc" => 8,
        "ZoomNoGrow" => 12,
        "RDoc" => 16,
        _ => return None,
    })
}

/// A flag as Rez writes it: a byte that is 1 or 0, and a zero byte.
fn flag(out: &mut Vec<u8>, on: bool) {
    out.push(on as u8);
    out.push(0);
}

/// A `WIND` resource.
#[derive(Clone, Debug)]
pub struct Window {
    pub bounds: Rect,
    pub proc_id: i16,
    pub visible: bool,
    pub go_away: bool,
    pub ref_con: u32,
    pub title: String,
    pub position: u16,
}

pub fn wind(w: &Window) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    rect(&mut out, w.bounds);
    word(&mut out, w.proc_id);
    flag(&mut out, w.visible);
    flag(&mut out, w.go_away);
    out.extend_from_slice(&w.ref_con.to_be_bytes());
    pstring(&mut out, &w.title, "the window's title")?;
    align(&mut out);
    out.extend_from_slice(&w.position.to_be_bytes());
    Ok(out)
}

/// A `DLOG` resource.
#[derive(Clone, Debug)]
pub struct Dialog {
    pub bounds: Rect,
    pub proc_id: i16,
    pub visible: bool,
    pub go_away: bool,
    pub ref_con: u32,
    pub ditl_id: i16,
    pub title: String,
    pub position: u16,
}

/// Where the item list's ID is in a `DLOG` resource.
pub const DLOG_DITL_OFFSET: usize = 18;

pub fn dlog(d: &Dialog) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    rect(&mut out, d.bounds);
    word(&mut out, d.proc_id);
    flag(&mut out, d.visible);
    flag(&mut out, d.go_away);
    out.extend_from_slice(&d.ref_con.to_be_bytes());
    debug_assert_eq!(out.len(), DLOG_DITL_OFFSET);
    word(&mut out, d.ditl_id);
    pstring(&mut out, &d.title, "the dialog's title")?;
    // The position is at an even offset; without the padding the Dialog
    // Manager reads it a byte early.
    align(&mut out);
    out.extend_from_slice(&d.position.to_be_bytes());
    Ok(out)
}

/// One of an alert's four stages (the first time it is shown, the second...).
#[derive(Clone, Copy, Debug)]
pub struct AlertStage {
    /// The button with the bold outline, which Return chooses: item 1, or
    /// item 2 when this is true.
    pub bold_is_item_2: bool,
    /// Whether the alert box is drawn at this stage.
    pub visible: bool,
    /// How many times it beeps, 0 to 3.
    pub sound: u8,
}

impl AlertStage {
    pub const SILENT: Self = AlertStage { bold_is_item_2: false, visible: true, sound: 0 };
    pub const BEEP: Self = AlertStage { bold_is_item_2: false, visible: true, sound: 1 };

    fn nibble(self) -> u16 {
        ((self.bold_is_item_2 as u16) << 3) | ((self.visible as u16) << 2) | (self.sound & 3) as u16
    }
}

/// Where the item list's ID is in an `ALRT` resource.
pub const ALRT_DITL_OFFSET: usize = 8;

/// An `ALRT` resource. `stages[0]` is the first stage.
pub fn alrt(bounds: Rect, ditl_id: i16, stages: [AlertStage; 4], position: u16) -> Vec<u8> {
    let mut out = Vec::new();
    rect(&mut out, bounds);
    word(&mut out, ditl_id);
    let packed = stages[0].nibble()
        | stages[1].nibble() << 4
        | stages[2].nibble() << 8
        | stages[3].nibble() << 12;
    out.extend_from_slice(&packed.to_be_bytes());
    out.extend_from_slice(&position.to_be_bytes());
    out
}

// ----------------------------------------------------------------------------
// DITL
// ----------------------------------------------------------------------------

/// What a dialog item is.
#[derive(Clone, Debug)]
pub enum ItemKind {
    Button(String),
    CheckBox(String),
    RadioButton(String),
    /// A control made from the `CNTL` resource with this ID.
    Control(i16),
    StaticText(String),
    EditText(String),
    /// The `ICON` (or `cicn`) resource with this ID.
    Icon(i16),
    /// The `PICT` resource with this ID.
    Picture(i16),
    /// An item the program draws.
    UserItem,
}

/// One item of a dialog or alert.
#[derive(Clone, Debug)]
pub struct DialogItem {
    pub bounds: Rect,
    pub kind: ItemKind,
    /// Whether a click in the item is reported to the program.
    pub enabled: bool,
}

/// A `DITL` resource.
pub fn ditl(items: &[DialogItem]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    word(&mut out, items.len() as i16 - 1);
    for item in items {
        out.extend_from_slice(&[0; 4]); // the Dialog Manager's handle
        rect(&mut out, item.bounds);
        let (code, text, id) = match &item.kind {
            ItemKind::UserItem => (0, None, None),
            ItemKind::Button(t) => (4, Some(t), None),
            ItemKind::CheckBox(t) => (5, Some(t), None),
            ItemKind::RadioButton(t) => (6, Some(t), None),
            ItemKind::Control(id) => (7, None, Some(*id)),
            ItemKind::StaticText(t) => (8, Some(t), None),
            ItemKind::EditText(t) => (16, Some(t), None),
            ItemKind::Icon(id) => (32, None, Some(*id)),
            ItemKind::Picture(id) => (64, None, Some(*id)),
        };
        out.push(code | if item.enabled { 0 } else { 0x80 });
        match (text, id) {
            (Some(text), _) => pstring(&mut out, text, "a dialog item's text")?,
            (None, Some(id)) => {
                out.push(2);
                word(&mut out, id);
            }
            (None, None) => out.push(0),
        }
        align(&mut out);
    }
    Ok(out)
}

// ----------------------------------------------------------------------------
// STR#, STR, vers, CNTL
// ----------------------------------------------------------------------------

/// A `STR#` resource: a list of strings.
pub fn strn(strings: &[String]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    word(&mut out, strings.len() as i16);
    for s in strings {
        pstring(&mut out, s, "a string")?;
    }
    Ok(out)
}

/// A `STR ` resource: one string. (For `p_rsrc!` of mac-toolbox-gui-macros,
/// which compiles this file too.)
#[allow(dead_code)]
pub fn string(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    pstring(&mut out, text, "a string")?;
    Ok(out)
}

/// Four characters: a file type or a creator code.
fn four(code: &str) -> Result<Vec<u8>, String> {
    let bytes = macroman::encode(code)?;
    if bytes.len() != 4 {
        return Err(format!("{:?} is not 4 characters", code));
    }
    Ok(bytes)
}

/// A bundle for `count` kinds of files: the `ICN#` of local ID n (its
/// resource ID is at [`bndl_icon`]; 0 here) and the `FREF` with the ID
/// `first + n`. Each count in it is one less than there are.
pub fn bndl(signature: &str, first: i16, count: usize) -> Result<Vec<u8>, String> {
    let mut data = four(signature)?;
    data.extend_from_slice(&[0, 0, 0, 1]);
    for (kind, base) in [(b"ICN#", None), (b"FREF", Some(first))] {
        data.extend_from_slice(kind);
        data.extend_from_slice(&(count as i16 - 1).to_be_bytes());
        for n in 0..count as i16 {
            data.extend_from_slice(&n.to_be_bytes());
            data.extend_from_slice(&base.map_or(0, |base| base + n).to_be_bytes());
        }
    }
    Ok(data)
}

/// Where in a bundle the resource ID of the icon `n` is.
pub fn bndl_icon(n: usize) -> usize {
    16 + 4 * n
}

/// A kind of file (its type) and the local ID of its icon in the bundle.
pub fn fref(file_type: &str, icon: i16) -> Result<Vec<u8>, String> {
    let mut data = four(file_type)?;
    data.extend_from_slice(&icon.to_be_bytes());
    data.push(0); // no name
    Ok(data)
}

/// A `vers` resource.
#[derive(Clone, Debug)]
pub struct Version {
    pub major: u8,
    pub minor: u8,
    pub patch: u8,
    /// 0x20 development, 0x40 alpha, 0x60 beta, 0x80 release
    pub stage: u8,
    pub non_release: u8,
    pub region: i16,
    pub short: String,
    pub long: String,
}

/// A number below 100 as two decimal digits, one in each half of a byte.
fn bcd(value: u8, what: &str) -> Result<u8, String> {
    if value > 99 {
        return Err(format!("{} {} does not fit in two digits", what, value));
    }
    Ok((value / 10) << 4 | value % 10)
}

pub fn vers(v: &Version) -> Result<Vec<u8>, String> {
    if v.minor > 9 || v.patch > 9 {
        return Err(format!(
            "version {}.{}.{}: the second and third numbers are one digit each",
            v.major, v.minor, v.patch
        ));
    }
    let mut out = vec![bcd(v.major, "the major version")?, v.minor << 4 | v.patch, v.stage, v.non_release];
    word(&mut out, v.region);
    pstring(&mut out, &v.short, "the short version string")?;
    pstring(&mut out, &v.long, "the long version string")?;
    Ok(out)
}

/// A `CNTL` resource.
#[derive(Clone, Debug)]
pub struct Control {
    pub bounds: Rect,
    pub value: i16,
    pub visible: bool,
    pub max: i16,
    pub min: i16,
    pub proc_id: i16,
    pub ref_con: u32,
    pub title: String,
}

pub fn cntl(c: &Control) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    rect(&mut out, c.bounds);
    word(&mut out, c.value);
    flag(&mut out, c.visible);
    word(&mut out, c.max);
    word(&mut out, c.min);
    word(&mut out, c.proc_id);
    out.extend_from_slice(&c.ref_con.to_be_bytes());
    pstring(&mut out, &c.title, "the control's title")?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    //! The expected bytes are what Apple's Rez (macOS `/usr/bin/Rez`) makes
    //! from the matching definition with the templates of Universal
    //! Interfaces 3.4; the definition is quoted above each test.
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }

    fn key(text: &str, key: char) -> MenuItem {
        MenuItem { key: Some(key), ..MenuItem::text(text) }
    }

    // resource 'MENU' (128) { 128, textMenuProc, 0x7FFFFFFD, enabled, apple,
    //   { "About Demo...", noIcon, noKey, noMark, plain; "-", noIcon, noKey, noMark, plain } };
    #[test]
    fn menu_apple() {
        let items = [MenuItem::text("About Demo..."), MenuItem::separator(), MenuItem::text("")];
        assert_eq!(
            hex(&menu(128, "\x14", &items).unwrap()),
            "00800000000000000000fffffffb01140d41626f75742044656d6f2e2e2e00000000012d0000000000"
        );
        let bad = [MenuItem::text(""), MenuItem::text("After")];
        assert!(menu(128, "X", &bad).is_err());
    }

    // resource 'MENU' (129) { 129, textMenuProc, 0x7FFFFFFB, enabled, "File",
    //   { "New", noIcon, "N", noMark, plain; "Open...", noIcon, "O", noMark, plain;
    //     "-", noIcon, noKey, noMark, plain; "Recent", noIcon, hierarchicalMenu, "\0xC8", plain;
    //     "Bold", 3, "B", check, bold } };
    #[test]
    fn menu_file() {
        let items = [
            key("New", 'N'),
            key("Open...", 'O'),
            MenuItem::separator(),
            MenuItem { submenu: 200, ..MenuItem::text("Recent") },
            MenuItem { icon: 3, mark: Some('\x12'), style: 1, ..key("Bold", 'B') },
        ];
        assert_eq!(
            hex(&menu(129, "File", &items).unwrap()),
            "00810000000000000000fffffff70446696c65034e6577004e0000074f70656e2e2e2e004f0000012d0000000006526563656e74001bc80004426f6c640342120100"
        );
    }

    // resource 'MBAR' (128) { { 128; 129 } };
    #[test]
    fn menu_bar() {
        assert_eq!(hex(&mbar(&[128, 129])), "000200800081");
    }

    // resource 'WIND' (128) { {50, 20, 350, 500}, zoomDocProc, visible, goAway, 0x0, "Main Document", noAutoCenter };
    // resource 'WIND' (129) { {-10, 20, 350, 500}, movableDBoxProc, invisible, noGoAway, 0x12345678, "Even", centerMainScreen };
    #[test]
    fn window() {
        let w = Window {
            bounds: [50, 20, 350, 500],
            proc_id: 8,
            visible: true,
            go_away: true,
            ref_con: 0,
            title: "Main Document".into(),
            position: position::NO_AUTO_CENTER,
        };
        assert_eq!(
            hex(&wind(&w).unwrap()),
            "00320014015e01f4000801000100000000000d4d61696e20446f63756d656e740000"
        );
        let w = Window {
            bounds: [-10, 20, 350, 500],
            proc_id: 5,
            visible: false,
            go_away: false,
            ref_con: 0x1234_5678,
            title: "Even".into(),
            position: position::CENTER_MAIN_SCREEN,
        };
        assert_eq!(hex(&wind(&w).unwrap()), "fff60014015e01f400050000000012345678044576656e00280a");
    }

    // resource 'DLOG' (256) { {80, 140, 260, 500}, dBoxProc, visible, noGoAway, 0x0, 256, "About All Resources Demo", centerMainScreen };
    // resource 'DLOG' (257) { {80, 140, 260, 500}, documentProc, invisible, goAway, 0x0, 300, "Odd", alertPositionMainScreen };
    #[test]
    fn dialog() {
        let d = Dialog {
            bounds: [80, 140, 260, 500],
            proc_id: 1,
            visible: true,
            go_away: false,
            ref_con: 0,
            ditl_id: 256,
            title: "About All Resources Demo".into(),
            position: position::CENTER_MAIN_SCREEN,
        };
        let bytes = dlog(&d).unwrap();
        assert_eq!(
            hex(&bytes),
            "0050008c010401f40001010000000000000001001841626f757420416c6c205265736f75726365732044656d6f00280a"
        );
        assert_eq!(&bytes[DLOG_DITL_OFFSET..DLOG_DITL_OFFSET + 2], &[1, 0]);
        let d = Dialog {
            proc_id: 0,
            visible: false,
            go_away: true,
            ditl_id: 300,
            title: "Odd".into(),
            position: position::ALERT_POSITION_MAIN_SCREEN,
            ..d
        };
        assert_eq!(hex(&dlog(&d).unwrap()), "0050008c010401f400000000010000000000012c034f6464300a");
    }

    // resource 'ALRT' (129) { {0, 0, 120, 360}, 129, { OK, visible, silent; (4 times) }, alertPositionMainScreen };
    // resource 'ALRT' (130) { {0, 0, 120, 360}, 130, { OK, visible, sound1; (4 times) }, centerMainScreen };
    #[test]
    fn alert() {
        let bytes = alrt([0, 0, 120, 360], 129, [AlertStage::SILENT; 4], position::ALERT_POSITION_MAIN_SCREEN);
        assert_eq!(hex(&bytes), "000000000078016800814444300a");
        assert_eq!(&bytes[ALRT_DITL_OFFSET..ALRT_DITL_OFFSET + 2], &[0, 129]);
        assert_eq!(
            hex(&alrt([0, 0, 120, 360], 130, [AlertStage::BEEP; 4], position::CENTER_MAIN_SCREEN)),
            "000000000078016800825555280a"
        );
    }

    // resource 'DITL' (256) { {
    //   {140, 130, 164, 210}, Button { enabled, "OK" };
    //   {140, 30, 164, 110}, Button { disabled, "Odd" };
    //   {10, 60, 26, 300}, StaticText { disabled, "caf\0x8E" };
    //   {30, 60, 46, 300}, EditText { enabled, "" };
    //   {50, 60, 66, 300}, CheckBox { enabled, "Check" };
    //   {70, 60, 86, 300}, RadioButton { enabled, "Radio" };
    //   {10, 10, 42, 42}, Icon { disabled, 128 };
    //   {50, 10, 82, 42}, Picture { disabled, 129 };
    //   {90, 10, 110, 42}, UserItem { disabled };
    //   {90, 60, 110, 300}, Control { enabled, 128 };
    // } };
    #[test]
    fn dialog_items() {
        let item = |bounds, kind, enabled| DialogItem { bounds, kind, enabled };
        let items = [
            item([140, 130, 164, 210], ItemKind::Button("OK".into()), true),
            item([140, 30, 164, 110], ItemKind::Button("Odd".into()), false),
            item([10, 60, 26, 300], ItemKind::StaticText("café".into()), false),
            item([30, 60, 46, 300], ItemKind::EditText("".into()), true),
            item([50, 60, 66, 300], ItemKind::CheckBox("Check".into()), true),
            item([70, 60, 86, 300], ItemKind::RadioButton("Radio".into()), true),
            item([10, 10, 42, 42], ItemKind::Icon(128), false),
            item([50, 10, 82, 42], ItemKind::Picture(129), false),
            item([90, 10, 110, 42], ItemKind::UserItem, false),
            item([90, 60, 110, 300], ItemKind::Control(128), true),
        ];
        assert_eq!(
            hex(&ditl(&items).unwrap()),
            "000900000000008c008200a400d204024f4b00000000008c001e00a4006e84034f64640000000000000a003c001a012c88046361668e00000000001e003c002e012c1000000000000032003c0042012c0505436865636b00000000000046003c0056012c0605526164696f0000000000000a000a002a002aa0020080000000000032000a0052002ac002008100000000005a000a006e002a800000000000005a003c006e012c07020080"
        );
        assert_eq!(hex(&ditl(&[]).unwrap()), "ffff");
    }

    // resource 'STR#' (128) { { "File not found"; "Ready"; "" } };
    #[test]
    fn string_list() {
        let strings = ["File not found".to_string(), "Ready".to_string(), String::new()];
        assert_eq!(hex(&strn(&strings).unwrap()), "00030e46696c65206e6f7420666f756e6405526561647900");
        assert!(strn(&["x".repeat(256)]).is_err());
        assert!(strn(&["\u{4e2d}".to_string()]).is_err());
    }

    // resource 'STR ' (128) { "Hi" };
    #[test]
    fn one_string() {
        assert_eq!(hex(&string("Hi").unwrap()), "024869");
        assert!(string(&"x".repeat(256)).is_err());
    }

    // resource 'vers' (1) { 0x12, 0x34, beta, 0x5, verUS, "12.3.4b5", "12.3.4b5, a test" };
    #[test]
    fn version() {
        let v = Version {
            major: 12,
            minor: 3,
            patch: 4,
            stage: 0x60,
            non_release: 5,
            region: 0,
            short: "12.3.4b5".into(),
            long: "12.3.4b5, a test".into(),
        };
        assert_eq!(
            hex(&vers(&v).unwrap()),
            "1234600500000831322e332e3462351031322e332e3462352c20612074657374"
        );
        assert!(vers(&Version { minor: 10, ..v }).is_err());
    }

    // resource 'CNTL' (128) { {140, 20, 170, 200}, 1, visible, 0, 200, 1008, 0x0, "Color:" };
    // resource 'CNTL' (129) { {10, 20, 26, 200}, 0, invisible, 100, 0, scrollBarProc, 0x7, "" };
    #[test]
    fn control() {
        let c = Control {
            bounds: [140, 20, 170, 200],
            value: 1,
            visible: true,
            max: 0,
            min: 200,
            proc_id: 1008,
            ref_con: 0,
            title: "Color:".into(),
        };
        assert_eq!(hex(&cntl(&c).unwrap()), "008c001400aa00c800010100000000c803f00000000006436f6c6f723a");
        let c = Control {
            bounds: [10, 20, 26, 200],
            value: 0,
            visible: false,
            max: 100,
            min: 0,
            proc_id: 16,
            ref_con: 7,
            title: String::new(),
        };
        assert_eq!(hex(&cntl(&c).unwrap()), "000a0014001a00c8000000000064000000100000000700");
    }
}
