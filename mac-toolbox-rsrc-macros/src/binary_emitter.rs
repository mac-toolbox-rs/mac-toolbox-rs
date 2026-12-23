//! The older way to define a resource: an attribute on a constant.
//!
//! ```rust,ignore
//! #[resource(WIND, id = 128)]
//! const MAIN_WINDOW: WindowResource = window! { bounds: [50, 20, 350, 500], ... };
//! ```
//!
//! The `resource` macro replaces the constant's value with the resource's
//! ID, so rustc never sees the expression: this module reads it. It takes
//! the forms the `mac-toolbox-rsrc` macros document (`window! { ... }`) and
//! the matching struct literal (`WindowResource { ... }`), and it reports
//! what it cannot read rather than guess: a field it does not know, or a
//! value that is not a literal.
//!
//! The layouts are in `crate::encode`.

use std::cell::RefCell;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use quote::quote;
use syn::{BinOp, Expr, Lit, UnOp};

use crate::encode::{self, position, AlertStage, ItemKind};
use crate::registry::Patch;

/// A resource's data, and the IDs in it that rustc fills in.
pub struct Encoded {
    pub data: Vec<u8>,
    pub patches: Vec<Patch>,
    /// Resources this one needs, made with it: type, ID and data.
    pub more: Vec<(String, i16, Vec<u8>)>,
}

impl From<Vec<u8>> for Encoded {
    fn from(data: Vec<u8>) -> Self {
        Encoded { data, patches: Vec::new(), more: Vec::new() }
    }
}

/// Generate binary resource data for a resource.
pub fn generate_binary(type_code: &str, id: i16, expr: &Expr) -> Result<Encoded, String> {
    match type_code {
        "MENU" => menu(id, expr),
        "MBAR" => mbar(expr),
        "DITL" => ditl(expr),
        "DLOG" => dlog(expr),
        "ALRT" => alrt(expr),
        "WIND" => wind(expr),
        "STR#" => strn(expr),
        "vers" => vers(expr),
        "ICON" => icon(expr, &[("data", 32, 4)]),
        "ICN#" => icon(expr, &[("icon", 32, 4), ("mask", 32, 4)]),
        "icl4" => icon(expr, &[("data", 32 * 16, 1)]),
        "icl8" => icon(expr, &[("data", 32 * 32, 1)]),
        "ics#" => icon(expr, &[("icon", 16, 2), ("mask", 16, 2)]),
        "ics4" => icon(expr, &[("data", 16 * 8, 1)]),
        "ics8" => icon(expr, &[("data", 16 * 16, 1)]),
        "BNDL" => bndl(id, expr),
        "CNTL" => cntl(expr),
        _ => Err(format!("Unsupported resource type: {}", type_code)),
    }
}

// ============================================================================
// Reading the expression
// ============================================================================

/// The arguments of a macro call, or the fields of a struct literal:
/// `name: value` pairs and values without a name, in order.
struct Fields {
    named: Vec<(String, TokenStream)>,
    positional: Vec<TokenStream>,
    /// The names that were asked for, to find the ones that were not.
    seen: RefCell<Vec<String>>,
}

impl Fields {
    fn of(expr: &Expr) -> Result<Fields, String> {
        match expr {
            Expr::Macro(m) => Ok(Fields::of_tokens(&m.mac.tokens)),
            Expr::Struct(s) => {
                let mut named = Vec::new();
                for field in &s.fields {
                    if let syn::Member::Named(ident) = &field.member {
                        let value = &field.expr;
                        named.push((ident.to_string(), quote!(#value)));
                    }
                }
                Ok(Fields { named, positional: Vec::new(), seen: RefCell::new(Vec::new()) })
            }
            Expr::Reference(r) => Fields::of(&r.expr),
            Expr::Paren(p) => Fields::of(&p.expr),
            Expr::Group(g) => Fields::of(&g.expr),
            _ => Err("expected a resource macro (such as window! { ... }) or a struct literal".to_string()),
        }
    }

    /// Split at the commas. A part that starts `name:` is a named value.
    fn of_tokens(tokens: &TokenStream) -> Fields {
        let mut named = Vec::new();
        let mut positional = Vec::new();
        let mut part: Vec<TokenTree> = Vec::new();
        let mut flush = |part: &mut Vec<TokenTree>| {
            if part.is_empty() {
                return;
            }
            let is_named = matches!(
                (&part[0], part.get(1)),
                (TokenTree::Ident(_), Some(TokenTree::Punct(p)))
                    if p.as_char() == ':' && p.spacing() == Spacing::Alone
            );
            if is_named {
                named.push((part[0].to_string(), part[2..].iter().cloned().collect()));
            } else {
                positional.push(part.iter().cloned().collect());
            }
            part.clear();
        };
        for token in tokens.clone() {
            match &token {
                TokenTree::Punct(p) if p.as_char() == ',' => flush(&mut part),
                _ => part.push(token),
            }
        }
        flush(&mut part);
        Fields { named, positional, seen: RefCell::new(Vec::new()) }
    }

    fn tokens(&self, name: &str) -> Option<&TokenStream> {
        self.seen.borrow_mut().push(name.to_string());
        self.named.iter().find(|(n, _)| n == name).map(|(_, t)| t)
    }

    /// The first of these names that is given.
    fn any(&self, names: &[&str]) -> Option<(String, Expr)> {
        let mut found = None;
        for name in names {
            if let Some(tokens) = self.tokens(name) {
                if found.is_none() {
                    found = syn::parse2::<Expr>(tokens.clone()).ok().map(|e| (name.to_string(), e));
                }
            }
        }
        found
    }

    fn expr(&self, name: &str) -> Result<Option<Expr>, String> {
        match self.tokens(name) {
            None => Ok(None),
            Some(tokens) => syn::parse2::<Expr>(tokens.clone())
                .map(Some)
                .map_err(|e| format!("cannot read '{}': {}", name, e)),
        }
    }

    fn required(&self, name: &str) -> Result<Expr, String> {
        self.expr(name)?.ok_or_else(|| format!("missing '{}'", name))
    }

    fn string(&self, name: &str) -> Result<String, String> {
        eval_str(&self.required(name)?).map_err(|e| format!("'{}': {}", name, e))
    }

    fn opt_string(&self, name: &str) -> Result<Option<String>, String> {
        match self.expr(name)? {
            None => Ok(None),
            Some(e) => eval_str(&e).map(Some).map_err(|e| format!("'{}': {}", name, e)),
        }
    }

    fn int(&self, name: &str, default: Option<i64>) -> Result<i64, String> {
        match (self.expr(name)?, default) {
            (Some(e), _) => eval_int(&e).map_err(|e| format!("'{}': {}", name, e)),
            (None, Some(d)) => Ok(d),
            (None, None) => Err(format!("missing '{}'", name)),
        }
    }

    fn i16(&self, name: &str, default: Option<i16>) -> Result<i16, String> {
        to_i16(self.int(name, default.map(i64::from))?, name)
    }

    /// A 32-bit value given as a signed or an unsigned number.
    fn u32(&self, name: &str, default: u32) -> Result<u32, String> {
        let value = self.int(name, Some(default as i64))?;
        if !(-(1i64 << 31)..(1i64 << 32)).contains(&value) {
            return Err(format!("'{}': {} does not fit in 32 bits", name, value));
        }
        Ok(value as u32)
    }

    fn boolean(&self, name: &str, default: bool) -> Result<bool, String> {
        match self.expr(name)? {
            None => Ok(default),
            Some(Expr::Lit(syn::ExprLit { lit: Lit::Bool(b), .. })) => Ok(b.value),
            Some(_) => Err(format!("'{}' is true or false", name)),
        }
    }

    fn rect(&self, name: &str) -> Result<encode::Rect, String> {
        eval_rect(&self.required(name)?).map_err(|e| format!("'{}': {}", name, e))
    }

    /// A value from a list of names (`position: CenterMainScreen`), or a number.
    fn named_value<T: TryFrom<i64>>(
        &self,
        name: &str,
        default: T,
        by_name: impl Fn(&str) -> Option<T>,
    ) -> Result<T, String> {
        let expr = match self.expr(name)? {
            None => return Ok(default),
            Some(e) => e,
        };
        if let Some(found) = last_segment(&expr).and_then(|n| by_name(&n)) {
            return Ok(found);
        }
        let value = eval_int(&expr).map_err(|_| format!("'{}': unknown value `{}`", name, quote!(#expr)))?;
        T::try_from(value).map_err(|_| format!("'{}': {} is out of range", name, value))
    }

    /// An error for a named value that nothing asked for.
    fn finish(&self, what: &str) -> Result<(), String> {
        let seen = self.seen.borrow();
        for (name, _) in &self.named {
            if !seen.contains(name) {
                return Err(format!("{} has no '{}'", what, name));
            }
        }
        Ok(())
    }
}

fn to_i16(value: i64, what: &str) -> Result<i16, String> {
    i16::try_from(value).map_err(|_| format!("'{}': {} does not fit in 16 bits", what, value))
}

/// The value of an integer expression made of literals.
fn eval_int(expr: &Expr) -> Result<i64, String> {
    match expr {
        Expr::Lit(syn::ExprLit { lit: Lit::Int(i), .. }) => i.base10_parse::<i64>().map_err(|e| e.to_string()),
        Expr::Paren(p) => eval_int(&p.expr),
        Expr::Group(g) => eval_int(&g.expr),
        Expr::Cast(c) => eval_int(&c.expr),
        Expr::Unary(u) => {
            let value = eval_int(&u.expr)?;
            match u.op {
                UnOp::Neg(_) => Ok(-value),
                UnOp::Not(_) => Ok(!value),
                _ => Err("not a number".to_string()),
            }
        }
        Expr::Binary(b) => {
            let (l, r) = (eval_int(&b.left)?, eval_int(&b.right)?);
            match b.op {
                BinOp::Add(_) => Ok(l + r),
                BinOp::Sub(_) => Ok(l - r),
                BinOp::Mul(_) => Ok(l * r),
                BinOp::Div(_) if r != 0 => Ok(l / r),
                BinOp::Shl(_) if (0..63).contains(&r) => Ok(l << r),
                BinOp::Shr(_) if (0..63).contains(&r) => Ok(l >> r),
                BinOp::BitOr(_) => Ok(l | r),
                BinOp::BitAnd(_) => Ok(l & r),
                BinOp::BitXor(_) => Ok(l ^ r),
                _ => Err("not a number".to_string()),
            }
        }
        _ => Err(format!("`{}` is not a number", quote!(#expr))),
    }
}

fn eval_str(expr: &Expr) -> Result<String, String> {
    match expr {
        Expr::Lit(syn::ExprLit { lit: Lit::Str(s), .. }) => Ok(s.value()),
        Expr::Paren(p) => eval_str(&p.expr),
        Expr::Group(g) => eval_str(&g.expr),
        _ => Err(format!("`{}` is not a string literal", quote!(#expr))),
    }
}

fn eval_char(expr: &Expr) -> Result<char, String> {
    match expr {
        Expr::Lit(syn::ExprLit { lit: Lit::Char(c), .. }) => Ok(c.value()),
        Expr::Lit(syn::ExprLit { lit: Lit::Str(s), .. }) if s.value().chars().count() == 1 => {
            Ok(s.value().chars().next().unwrap())
        }
        _ => Err(format!("`{}` is not a character", quote!(#expr))),
    }
}

/// The elements of `[a, b]`, `&[a, b]` or `[a; n]`.
fn elements(expr: &Expr) -> Result<Vec<Expr>, String> {
    match expr {
        Expr::Array(a) => Ok(a.elems.iter().cloned().collect()),
        Expr::Reference(r) => elements(&r.expr),
        Expr::Paren(p) => elements(&p.expr),
        Expr::Group(g) => elements(&g.expr),
        Expr::Repeat(r) => {
            let count = eval_int(&r.len)?;
            if !(0..=65536).contains(&count) {
                return Err("too many elements".to_string());
            }
            Ok(vec![(*r.expr).clone(); count as usize])
        }
        _ => Err(format!("`{}` is not a list", quote!(#expr))),
    }
}

/// `[top, left, bottom, right]`, `Rect::new(...)` or `Rect::from_array([...])`.
fn eval_rect(expr: &Expr) -> Result<encode::Rect, String> {
    let values = match expr {
        Expr::Call(call) if call.args.len() == 1 => elements(&call.args[0])?,
        Expr::Call(call) => call.args.iter().cloned().collect(),
        other => elements(other)?,
    };
    if values.len() != 4 {
        return Err("a rectangle is 4 numbers: [top, left, bottom, right]".to_string());
    }
    let mut rect = [0i16; 4];
    for (n, value) in values.iter().enumerate() {
        rect[n] = to_i16(eval_int(value)?, "a rectangle")?;
    }
    Ok(rect)
}

/// The last name of a path: `Document` of `WindowProc::Document`.
fn last_segment(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        Expr::Paren(p) => last_segment(&p.expr),
        Expr::Group(g) => last_segment(&g.expr),
        _ => None,
    }
}

/// A 16-bit number in a resource that may be any constant expression: its
/// value if it is made of literals, and otherwise 0 and a patch that has
/// rustc write the value at `offset`.
fn number_or_patch(expr: &Expr, offset: usize, what: &str, patches: &mut Vec<Patch>) -> Result<i16, String> {
    match eval_int(expr) {
        Ok(value) => to_i16(value, what),
        Err(_) => {
            patches.push(Patch { offset, expr: format!("({}) as i16", quote!(#expr)), bytes: 0 });
            Ok(0)
        }
    }
}

/// The item list of a dialog or alert: `ditl: ABOUT_ITEMS`, the constant of
/// a `DITL` resource, or `ditl_id: 128`.
fn ditl_reference(fields: &Fields, offset: usize, patches: &mut Vec<Patch>) -> Result<i16, String> {
    let ditl = fields.expr("ditl")?;
    let ditl_id = fields.expr("ditl_id")?;
    match (ditl, ditl_id) {
        (Some(_), Some(_)) => Err("give 'ditl' or 'ditl_id', not both".to_string()),
        (None, None) => Err("missing 'ditl' (a DITL resource's constant) or 'ditl_id'".to_string()),
        (None, Some(expr)) => number_or_patch(&expr, offset, "ditl_id", patches),
        (Some(expr), None) => {
            // `ABOUT_ITEMS` or `ABOUT_ITEMS.get()`
            let target = match &expr {
                Expr::MethodCall(call) if call.method == "get" && call.args.is_empty() => (*call.receiver).clone(),
                other => other.clone(),
            };
            if let Ok(value) = eval_int(&target) {
                return to_i16(value, "ditl");
            }
            patches.push(Patch::resource_id(offset, &quote!(#target).to_string(), "DialogItems"));
            Ok(0)
        }
    }
}

// ============================================================================
// Menus
// ============================================================================

/// A parsed menu item with optional enum variant association.
pub struct MenuItem {
    pub item: encode::MenuItem,
    /// The enum variant path (e.g., "FileItem::New") if specified with `=> Variant`.
    pub enum_variant: Option<String>,
}

/// The items of a `menu_def! { title: ..., items: [...] }` expression.
pub fn extract_menu_items_from_macro(expr: &Expr) -> Result<Vec<MenuItem>, String> {
    let fields = match expr {
        Expr::Macro(m) => Fields::of_tokens(&m.mac.tokens),
        _ => return Err("a menu is defined with menu_def! { title: ..., items: [...] }".to_string()),
    };
    menu_items(&fields)
}

fn menu_items(fields: &Fields) -> Result<Vec<MenuItem>, String> {
    let list = match fields.tokens("items") {
        None => return Ok(Vec::new()),
        Some(tokens) => tokens.clone(),
    };
    let mut trees = list.into_iter();
    let group = match (trees.next(), trees.next()) {
        (Some(TokenTree::Group(g)), None) if g.delimiter() == Delimiter::Bracket => g,
        _ => return Err("'items' is a list: [item!(...), separator!(), ...]".to_string()),
    };

    // Each part is `item!(...)`, `item!(...) => Enum::Variant` or `separator!()`.
    let mut items = Vec::new();
    let mut part: Vec<TokenTree> = Vec::new();
    let mut parts: Vec<Vec<TokenTree>> = Vec::new();
    for token in group.stream() {
        match &token {
            TokenTree::Punct(p) if p.as_char() == ',' => parts.push(std::mem::take(&mut part)),
            _ => part.push(token),
        }
    }
    parts.push(part);
    for part in parts.into_iter().filter(|p| !p.is_empty()) {
        let text: String = part.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" ");
        let (name, body) = match (&part[0], part.get(1), part.get(2)) {
            (TokenTree::Ident(name), Some(TokenTree::Punct(bang)), Some(TokenTree::Group(body)))
                if bang.as_char() == '!' =>
            {
                (name.to_string(), body.stream())
            }
            _ => return Err(format!("`{}` is not a menu item: use item!(...) or separator!()", text)),
        };
        let enum_variant = match part.get(3..) {
            None | Some([]) => None,
            Some([TokenTree::Punct(a), TokenTree::Punct(b), path @ ..])
                if a.as_char() == '=' && b.as_char() == '>' && !path.is_empty() =>
            {
                Some(path.iter().map(|t| t.to_string()).collect::<String>())
            }
            Some(_) => return Err(format!("`{}`: after the item comes `=> Enum::Variant` or nothing", text)),
        };
        let item = match name.as_str() {
            "separator" => encode::MenuItem::separator(),
            "item" => menu_item(&body)?,
            other => return Err(format!("`{}!` is not a menu item: use item!(...) or separator!()", other)),
        };
        items.push(MenuItem { item, enum_variant });
    }
    Ok(items)
}

/// `item!("Text", cmd: 'N', style: TextStyle::BOLD, submenu: 200, icon: 1, mark: '\x12')`
fn menu_item(body: &TokenStream) -> Result<encode::MenuItem, String> {
    let fields = Fields::of_tokens(body);
    let text = match fields.positional.as_slice() {
        [text] => syn::parse2::<Expr>(text.clone()).map_err(|e| e.to_string()).and_then(|e| eval_str(&e))?,
        _ => return Err("a menu item starts with its text: item!(\"Open...\", cmd: 'O')".to_string()),
    };
    let mut item = encode::MenuItem::text(&text);
    if let Some(e) = fields.expr("cmd")? {
        item.key = Some(eval_char(&e).map_err(|e| format!("'cmd': {}", e))?);
    }
    if let Some(e) = fields.expr("mark")? {
        item.mark = Some(eval_char(&e).map_err(|e| format!("'mark': {}", e))?);
    }
    if let Some(e) = fields.expr("style")? {
        item.style = text_style(&e)?;
    }
    item.icon = u8::try_from(fields.int("icon", Some(0))?).map_err(|_| "'icon' is 0 to 255".to_string())?;
    item.submenu = fields.i16("submenu", Some(0))?;
    item.disabled = !fields.boolean("enabled", true)?;
    fields.finish("a menu item")?;
    Ok(item)
}

/// `TextStyle::BOLD`, `TextStyle::BOLD.combine(TextStyle::ITALIC)` or a number.
fn text_style(expr: &Expr) -> Result<u8, String> {
    if let Expr::MethodCall(call) = expr {
        if call.method == "combine" && call.args.len() == 1 {
            return Ok(text_style(&call.receiver)? | text_style(&call.args[0])?);
        }
    }
    let by_name = match last_segment(expr).as_deref() {
        Some("PLAIN") => Some(0),
        Some("BOLD") => Some(1),
        Some("ITALIC") => Some(2),
        Some("UNDERLINE") => Some(4),
        Some("OUTLINE") => Some(8),
        Some("SHADOW") => Some(16),
        Some("CONDENSE") => Some(32),
        Some("EXTEND") => Some(64),
        _ => None,
    };
    match by_name {
        Some(bits) => Ok(bits),
        None => eval_int(expr)
            .ok()
            .and_then(|v| u8::try_from(v).ok())
            .filter(|v| *v < 0x80)
            .ok_or_else(|| format!("'style': `{}` is not a text style", quote!(#expr))),
    }
}

fn menu(id: i16, expr: &Expr) -> Result<Encoded, String> {
    let fields = match expr {
        Expr::Macro(m) => Fields::of_tokens(&m.mac.tokens),
        _ => return Err("a menu is defined with menu_def! { title: ..., items: [...] }".to_string()),
    };
    let title = fields.string("title")?;
    let mut items: Vec<encode::MenuItem> = menu_items(&fields)?.into_iter().map(|i| i.item).collect();
    // `enabled` is the flags word: bit 0 for the menu, bit n for item n.
    let mask = fields.u32("enabled", 0xFFFF_FFFF)?;
    for (n, item) in items.iter_mut().enumerate().take(31) {
        if mask & (1 << (n + 1)) == 0 {
            item.disabled = true;
        }
    }
    fields.finish("a menu")?;
    let mut data = encode::menu(id, &title, &items)?;
    if mask & 1 == 0 {
        data[13] &= !1; // the whole menu is disabled
    }
    Ok(data.into())
}

fn mbar(expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let menus: Vec<Expr> = match fields.expr("menus")? {
        Some(list) => elements(&list)?,
        None => fields
            .positional
            .iter()
            .map(|t| syn::parse2::<Expr>(t.clone()).map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?,
    };
    fields.finish("a menu bar")?;
    let mut patches = Vec::new();
    let mut ids = Vec::new();
    for (n, menu) in menus.iter().enumerate() {
        ids.push(number_or_patch(menu, 2 + 2 * n, "a menu ID", &mut patches)?);
    }
    Ok(Encoded { data: encode::mbar(&ids), patches, more: Vec::new() })
}

// ============================================================================
// Dialogs, alerts, windows
// ============================================================================

fn ditl(expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let list = elements(&fields.required("items")?)?;
    fields.finish("a dialog item list")?;

    let mut items = Vec::new();
    let mut patches = Vec::new();
    for item_expr in &list {
        let (name, f) = match item_expr {
            Expr::Macro(m) => (m.mac.path.segments.last().map(|s| s.ident.to_string()), Fields::of_tokens(&m.mac.tokens)),
            Expr::Struct(s) => (s.path.segments.last().map(|s| s.ident.to_string()), Fields::of(item_expr)?),
            other => return Err(format!("`{}` is not a dialog item", quote!(#other))),
        };
        let name = name.unwrap_or_default();
        let bounds = f.rect("bounds")?;
        // The text is the value without a name, or `title` or `text`.
        let text = || -> Result<String, String> {
            match (f.positional.first(), f.any(&["title", "text"])) {
                (Some(tokens), _) => {
                    syn::parse2::<Expr>(tokens.clone()).map_err(|e| e.to_string()).and_then(|e| eval_str(&e))
                }
                (None, Some((_, e))) => eval_str(&e),
                (None, None) => Ok(String::new()),
            }
        };
        // Where this item starts, and in it where a resource ID is.
        let start = encode::ditl(&items)?.len();
        let id = |patches: &mut Vec<Patch>| -> Result<i16, String> {
            let (_, e) = f
                .any(&["id", "icon_id", "pict_id", "cntl_id"])
                .ok_or_else(|| format!("{} needs the resource it shows: id: 128", name))?;
            number_or_patch(&e, start + 14, "id", patches)
        };
        let (kind, enabled) = match name.as_str() {
            "button" | "Button" => (ItemKind::Button(text()?), true),
            "checkbox" | "CheckBox" => (ItemKind::CheckBox(text()?), true),
            "radio" | "RadioButton" => (ItemKind::RadioButton(text()?), true),
            "static_text" | "StaticText" => (ItemKind::StaticText(text()?), false),
            "edit_text" | "EditText" => (ItemKind::EditText(text()?), true),
            "icon" | "Icon" => (ItemKind::Icon(id(&mut patches)?), false),
            "picture" | "Picture" => (ItemKind::Picture(id(&mut patches)?), false),
            "control" | "Control" => (ItemKind::Control(id(&mut patches)?), true),
            "user_item" | "UserItem" => (ItemKind::UserItem, false),
            other => return Err(format!("Unknown dialog item: {}", other)),
        };
        let enabled = f.boolean("enabled", enabled)?;
        // `default: true` on a button is accepted: item 1 is the default.
        f.boolean("default", false)?;
        f.finish(&format!("the item {}", name))?;
        items.push(encode::DialogItem { bounds, kind, enabled });
    }
    Ok(Encoded { data: encode::ditl(&items)?, patches, more: Vec::new() })
}

fn proc_id(fields: &Fields, default: i16) -> Result<i16, String> {
    fields.named_value("proc_id", default, encode::window_proc_by_name)
}

fn dlog(expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let mut patches = Vec::new();
    let dialog = encode::Dialog {
        bounds: fields.rect("bounds")?,
        proc_id: proc_id(&fields, 1)?,
        visible: fields.boolean("visible", true)?,
        go_away: fields.boolean("go_away", false)?,
        ref_con: fields.u32("ref_con", 0)?,
        ditl_id: ditl_reference(&fields, encode::DLOG_DITL_OFFSET, &mut patches)?,
        title: fields.opt_string("title")?.unwrap_or_default(),
        position: fields.named_value("position", position::CENTER_MAIN_SCREEN, position::by_name)?,
    };
    fields.finish("a dialog")?;
    Ok(Encoded { data: encode::dlog(&dialog)?, patches, more: Vec::new() })
}

fn alrt(expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let mut patches = Vec::new();
    let bounds = fields.rect("bounds")?;
    let ditl_id = ditl_reference(&fields, encode::ALRT_DITL_OFFSET, &mut patches)?;
    // `stages` is the word of the resource (0x4444: the alert is drawn, item
    // 1 is the default, no beep), or AlertStages::DEFAULT for that.
    let stages = match fields.expr("stages")? {
        None => 0x4444,
        Some(e) if last_segment(&e).as_deref() == Some("DEFAULT") => 0x4444,
        Some(e) => u16::try_from(eval_int(&e).map_err(|_| {
            "'stages' is AlertStages::DEFAULT or the 16-bit word (0x5555 beeps at every stage)".to_string()
        })?)
        .map_err(|_| "'stages' is 16 bits".to_string())?,
    };
    let stage = |n: u16| AlertStage {
        bold_is_item_2: stages >> (4 * n) & 8 != 0,
        visible: stages >> (4 * n) & 4 != 0,
        sound: (stages >> (4 * n) & 3) as u8,
    };
    let position = fields.named_value("position", position::ALERT_POSITION_MAIN_SCREEN, position::by_name)?;
    fields.finish("an alert")?;
    let data = encode::alrt(bounds, ditl_id, [stage(0), stage(1), stage(2), stage(3)], position);
    Ok(Encoded { data, patches, more: Vec::new() })
}

fn wind(expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let window = encode::Window {
        bounds: fields.rect("bounds")?,
        proc_id: proc_id(&fields, 0)?,
        visible: fields.boolean("visible", true)?,
        go_away: fields.boolean("go_away", true)?,
        ref_con: fields.u32("ref_con", 0)?,
        title: fields.opt_string("title")?.unwrap_or_default(),
        position: fields.named_value("position", position::NO_AUTO_CENTER, position::by_name)?,
    };
    fields.finish("a window")?;
    Ok(encode::wind(&window)?.into())
}

// ============================================================================
// Strings, versions, icons, controls
// ============================================================================

fn strn(expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let list: Vec<Expr> = match fields.expr("strings")? {
        Some(list) => elements(&list)?,
        None => fields
            .positional
            .iter()
            .map(|t| syn::parse2::<Expr>(t.clone()).map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?,
    };
    fields.finish("a string list")?;
    let strings = list.iter().map(eval_str).collect::<Result<Vec<_>, _>>()?;
    Ok(encode::strn(&strings)?.into())
}

fn vers(expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let byte = |name: &str, default: Option<i64>| -> Result<u8, String> {
        u8::try_from(fields.int(name, default)?).map_err(|_| format!("'{}' is 0 to 255", name))
    };
    let string = |names: [&str; 2]| -> Result<String, String> {
        match fields.any(&names) {
            Some((name, e)) => eval_str(&e).map_err(|e| format!("'{}': {}", name, e)),
            None => Err(format!("missing '{}'", names[0])),
        }
    };
    let version = encode::Version {
        major: byte("major", None)?,
        minor: byte("minor", None)?,
        patch: byte("patch", Some(0))?,
        stage: fields.named_value("stage", 0x80u8, |name| match name {
            "Development" => Some(0x20),
            "Alpha" => Some(0x40),
            "Beta" => Some(0x60),
            "Release" | "Final" => Some(0x80),
            _ => None,
        })?,
        non_release: byte("non_release", Some(0))?,
        region: fields.i16("region", Some(0))?,
        short: string(["short", "short_string"])?,
        long: string(["long", "long_string"])?,
    };
    fields.finish("a version")?;
    Ok(encode::vers(&version)?.into())
}

/// An icon: for each part, the field's name, how many numbers it holds and
/// the size of each in bytes. `ICON` is 32 rows of 32 bits; `ICN#` and
/// `ics#` are an icon and its mask; `icl8` is 32 rows of 32 pixels, a byte
/// each, given as 32 lists or as one list. `include_bytes!("icon.icl8")` in
/// place of the struct takes the whole resource from a file.
fn icon(expr: &Expr, parts: &[(&str, usize, usize)]) -> Result<Encoded, String> {
    if let Expr::Macro(m) = expr {
        if m.mac.path.segments.last().is_some_and(|s| s.ident == "include_bytes") {
            let bytes = parts.iter().map(|&(_, count, size)| count * size).sum();
            // rustc reads the file, and says so when its length is another.
            let patch = Patch { offset: 0, expr: quote!(#expr).to_string(), bytes };
            return Ok(Encoded { data: vec![0; bytes], patches: vec![patch], more: Vec::new() });
        }
    }
    let fields = Fields::of(expr)?;
    let mut data = Vec::new();
    for &(name, count, size) in parts {
        let mut values = Vec::new();
        for element in elements(&fields.required(name)?)? {
            match elements(&element) {
                Ok(row) => values.extend(row),
                Err(_) => values.push(element),
            }
        }
        if values.len() != count {
            return Err(format!("'{}' holds {} numbers, not {}", name, count, values.len()));
        }
        for value in &values {
            let value = eval_int(value).map_err(|e| format!("'{}': {}", name, e))?;
            if !(0..1i64 << (8 * size)).contains(&value) {
                return Err(format!("'{}': {:#x} does not fit in {} bits", name, value, 8 * size));
            }
            data.extend_from_slice(&value.to_be_bytes()[8 - size..]);
        }
    }
    fields.finish("an icon")?;
    Ok(data.into())
}

/// A bundle, and the resources it needs: a `FREF` for each kind of file (from
/// the bundle's own ID on) and the signature, a resource whose type is the
/// creator code.
fn bndl(id: i16, expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let (signature, about) = (fields.string("signature")?, fields.string("about")?);
    let files = elements(&fields.required("files")?)?;
    fields.finish("a bundle")?;
    if files.is_empty() {
        return Err("a bundle names one kind of file at least".to_string());
    }
    let mut data = encode::bndl(&signature, id, files.len())?;
    let (mut patches, mut more) = (Vec::new(), vec![(signature, 0, encode::string(&about)?)]);
    for (n, file) in files.iter().enumerate() {
        let Expr::Tuple(syn::ExprTuple { elems, .. }) = file else {
            return Err(format!("`{}` is not a kind of file: (\"APPL\", ICONS)", quote!(#file)));
        };
        let (Some(kind), Some(icon), 2) = (elems.first(), elems.last(), elems.len()) else {
            return Err("a kind of file is its type and its icon: (\"APPL\", ICONS)".to_string());
        };
        let offset = encode::bndl_icon(n);
        match eval_int(icon) {
            Ok(value) => data[offset..offset + 2].copy_from_slice(&to_i16(value, "an icon's ID")?.to_be_bytes()),
            Err(_) => patches.push(Patch::resource_id(offset, &quote!(#icon).to_string(), "IconMask")),
        }
        more.push(("FREF".to_string(), id + n as i16, encode::fref(&eval_str(kind)?, n as i16)?));
    }
    Ok(Encoded { data, patches, more })
}

fn cntl(expr: &Expr) -> Result<Encoded, String> {
    let fields = Fields::of(expr)?;
    let mut patches = Vec::new();
    let mut number = |name: &str, offset: usize, default: Option<i16>| -> Result<i16, String> {
        match (fields.expr(name)?, default) {
            (Some(e), _) => number_or_patch(&e, offset, name, &mut patches),
            (None, Some(d)) => Ok(d),
            (None, None) => Err(format!("missing '{}'", name)),
        }
    };
    let control = encode::Control {
        bounds: fields.rect("bounds")?,
        value: number("value", 8, Some(0))?,
        visible: fields.boolean("visible", true)?,
        max: number("max", 12, Some(0))?,
        min: number("min", 14, Some(0))?,
        proc_id: number("proc_id", 16, None)?,
        ref_con: fields.u32("ref_con", 0)?,
        title: fields.opt_string("title")?.unwrap_or_default(),
    };
    fields.finish("a control")?;
    Ok(Encoded { data: encode::cntl(&control)?, patches, more: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }

    fn encode(type_code: &str, source: &str) -> Result<Encoded, String> {
        generate_binary(type_code, 128, &syn::parse_str::<Expr>(source).unwrap())
    }

    // The expected bytes are those of `encode`'s tests, which are Apple's.
    #[test]
    fn menu_macro() {
        let e = encode(
            "MENU",
            r#"menu_def! { title: "\x14", items: [item!("About Demo...") => AppleItem::About, separator!(), item!("")] }"#,
        )
        .unwrap();
        assert_eq!(
            hex(&e.data),
            "00800000000000000000fffffffb01140d41626f75742044656d6f2e2e2e00000000012d0000000000"
        );
        let source = r#"menu_def! { title: "File", items: [
            item!("New", cmd: 'N') => FileItem::New, item!("Open...", cmd: 'O'), separator!(),
            item!("Recent", submenu: 200),
            item!("Bold", cmd: 'B', icon: 3, mark: '\x12', style: TextStyle::BOLD) ] }"#;
        let expr = syn::parse_str::<Expr>(source).unwrap();
        assert_eq!(
            hex(&generate_binary("MENU", 129, &expr).unwrap().data),
            "00810000000000000000fffffff70446696c65034e6577004e0000074f70656e2e2e2e004f0000012d0000000006526563656e74001bc80004426f6c640342120100"
        );
        let items = extract_menu_items_from_macro(&expr).unwrap();
        assert_eq!(items.len(), 5);
        assert_eq!(items[0].enum_variant.as_deref(), Some("FileItem::New"));
        assert!(items[1].enum_variant.is_none());
        assert!(encode("MENU", r#"menu_def! { title: "X", items: [item!("A", key: 'N')] }"#).is_err());
    }

    #[test]
    fn window_macro_and_struct() {
        let expected = "fff60014015e01f400050000000012345678044576656e00280a";
        let e = encode(
            "WIND",
            r#"window! { bounds: [-10, 20, 350, 500], title: "Even", proc_id: WindowProc::MovableDBox,
                visible: false, go_away: false, ref_con: 0x12345678, position: CenterMainScreen }"#,
        )
        .unwrap();
        assert_eq!(hex(&e.data), expected);
        let e = encode(
            "WIND",
            r#"WindowResource { bounds: Rect::new(-10, 20, 350, 500), title: "Even", proc_id: WindowProc::MovableDBox,
                visible: false, go_away: false, ref_con: 0x12345678, position: DialogPosition::CenterMainScreen }"#,
        )
        .unwrap();
        assert_eq!(hex(&e.data), expected);
        assert!(encode("WIND", r#"window! { bounds: [0, 0, 1, 1], title: "X", proc_id: 0, colour: 1 }"#).is_err());
        assert!(encode("WIND", r#"window! { bounds: [0, 0, 1], title: "X", proc_id: 0 }"#).is_err());
    }

    #[test]
    fn dialog_reference() {
        let e = encode(
            "DLOG",
            r#"dlog! { bounds: [80, 140, 260, 500], title: "Odd", proc_id: 0, visible: false, go_away: true,
                ditl_id: 300, position: AlertPositionMainScreen }"#,
        )
        .unwrap();
        assert_eq!(hex(&e.data), "0050008c010401f400000000010000000000012c034f6464300a");
        assert!(e.patches.is_empty());
        // A constant: rustc fills the ID in.
        let e = encode(
            "DLOG",
            r#"dlog! { bounds: [80, 140, 260, 500], title: "Odd", proc_id: 0, visible: false, go_away: true,
                ditl: other_crate::ABOUT_ITEMS, position: AlertPositionMainScreen }"#,
        )
        .unwrap();
        assert_eq!(hex(&e.data), "0050008c010401f400000000010000000000 0000 034f6464300a".replace(' ', ""));
        assert_eq!(e.patches.len(), 1);
        assert_eq!(e.patches[0].offset, 18);
        assert!(e.patches[0].expr.contains("DialogItems"));
        assert!(e.patches[0].expr.contains("other_crate :: ABOUT_ITEMS"));
        let e = encode("ALRT", r#"alert! { bounds: [0, 0, 120, 360], ditl: ITEMS.get(), stages: 0x5555, position: CenterMainScreen }"#).unwrap();
        assert_eq!(hex(&e.data), "000000000078016800005555280a");
        assert_eq!(e.patches[0].offset, 8);
        let e = encode("ALRT", r#"alert! { bounds: [0, 0, 120, 360], ditl_id: 129 }"#).unwrap();
        assert_eq!(hex(&e.data), "000000000078016800814444300a");
    }

    #[test]
    fn dialog_items_macro() {
        let e = encode(
            "DITL",
            r#"dialog! { items: [
                button!(bounds: [140, 130, 164, 210], "OK"),
                button!(bounds: [140, 30, 164, 110], "Odd", enabled: false),
                static_text!(bounds: [10, 60, 26, 300], "café"),
                edit_text!(bounds: [30, 60, 46, 300], ""),
                checkbox!(bounds: [50, 60, 66, 300], "Check"),
                radio!(bounds: [70, 60, 86, 300], "Radio"),
                icon!(bounds: [10, 10, 42, 42], id: 128),
                picture!(bounds: [50, 10, 82, 42], id: 129),
                user_item!(bounds: [90, 10, 110, 42]),
                control!(bounds: [90, 60, 110, 300], id: POPUP.get()),
            ] }"#,
        )
        .unwrap();
        assert_eq!(
            hex(&e.data),
            "000900000000008c008200a400d204024f4b00000000008c001e00a4006e84034f64640000000000000a003c001a012c88046361668e00000000001e003c002e012c1000000000000032003c0042012c0505436865636b00000000000046003c0056012c0605526164696f0000000000000a000a002a002aa0020080000000000032000a0052002ac002008100000000005a000a006e002a800000000000005a003c006e012c07020000"
        );
        // The control's ID is the last two bytes.
        assert_eq!(e.patches.len(), 1);
        assert_eq!(e.patches[0].offset, e.data.len() - 2);
        assert!(encode("DITL", r#"dialog! { items: [icon!(bounds: [0, 0, 1, 1])] }"#).is_err());
    }

    #[test]
    fn lists_versions_controls() {
        let e = encode("STR#", r#"string_list!["File not found", "Ready", ""]"#).unwrap();
        assert_eq!(hex(&e.data), "00030e46696c65206e6f7420666f756e6405526561647900");
        let e = encode("STR#", r#"StringListResource { strings: &["File not found", "Ready", ""] }"#).unwrap();
        assert_eq!(hex(&e.data), "00030e46696c65206e6f7420666f756e6405526561647900");
        assert!(encode("STR#", r#"string_list!["a", NOT_A_LITERAL]"#).is_err());
        assert_eq!(hex(&encode("MBAR", "mbar_def![128, 129]").unwrap().data), "000200800081");
        let e = encode("MBAR", "mbar_def![128, FILE_MENU.get()]").unwrap();
        assert_eq!((hex(&e.data).as_str(), e.patches[0].offset), ("000200800000", 4));
        let e = encode(
            "vers",
            r#"version! { major: 12, minor: 3, patch: 4, stage: ReleaseStage::Beta, non_release: 5, region: 0,
                short: "12.3.4b5", long: "12.3.4b5, a test" }"#,
        )
        .unwrap();
        assert_eq!(hex(&e.data), "1234600500000831322e332e3462351031322e332e3462352c20612074657374");
        let e = encode(
            "CNTL",
            r#"control! { bounds: [140, 20, 170, 200], value: 1, visible: true, max: 0, min: 200, proc_id: 1008,
                ref_con: 0, title: "Color:" }"#,
        )
        .unwrap();
        assert_eq!(hex(&e.data), "008c001400aa00c800010100000000c803f00000000006436f6c6f723a");
    }

    #[test]
    fn icons() {
        let e = encode("ICON", "IconResource { data: [0x80000001; 32] }").unwrap();
        assert_eq!(e.data.len(), 128);
        assert_eq!(&e.data[..8], &[0x80, 0, 0, 1, 0x80, 0, 0, 1]);
        let e = encode("ICN#", "IconMaskResource { icon: [1; 32], mask: [0xFFFFFFFF; 32] }").unwrap();
        assert_eq!((e.data.len(), e.data[3], e.data[128]), (256, 1, 0xFF));
        let e = encode("ics#", "SmallIconResource { icon: [0x8001; 16], mask: [0xFFFF; 16] }").unwrap();
        assert_eq!((e.data.len(), e.data[0], e.data[1]), (64, 0x80, 1));
        let e = encode("icl8", "IconColor8Resource { data: [[7; 32]; 32] }").unwrap();
        assert_eq!((e.data.len(), e.data[1023]), (1024, 7));
        assert!(encode("ICON", "IconResource { data: [0; 31] }").is_err());
        assert!(encode("ics#", "SmallIconResource { icon: [0x10000; 16], mask: [0; 16] }").is_err());
        let e = encode("icl4", "IconColor4Resource { data: [[0xF0; 16]; 32] }").unwrap();
        assert_eq!(hex(&e.data), "f0".repeat(512));
        let e = encode("ics4", "SmallIconColor4Resource { data: [[1; 8]; 16] }").unwrap();
        assert_eq!(hex(&e.data), "01".repeat(128));
        let e = encode("ics8", "SmallIconColor8Resource { data: [[1; 16]; 16] }").unwrap();
        assert_eq!(hex(&e.data), "01".repeat(256));
        // A file: rustc fills it in.
        for (kind, bytes) in [("ICON", 128), ("ICN#", 256), ("icl4", 512), ("icl8", 1024), ("ics#", 64), ("ics4", 128), ("ics8", 256)] {
            let e = encode(kind, "include_bytes!(\"icon\")").unwrap();
            assert_eq!((e.data.len(), e.patches.len(), e.patches[0].bytes), (bytes, 1, bytes), "{kind}");
        }
        assert!(encode("vers", "include_bytes!(\"icon\")").is_err());
    }

    #[test]
    fn bundles() {
        let e = encode("BNDL", r#"BundleResource { signature: "ABCD", about: "A", files: [("APPL", 128), ("TEXT", ICONS)] }"#).unwrap();
        // Counts are one less; local ID 1's icon is written by rustc.
        assert_eq!(hex(&e.data), concat!("41424344", "0000", "0001",
            "49434e23", "0001", "0000", "0080", "0001", "0000",
            "46524546", "0001", "0000", "0080", "0001", "0081"));
        assert_eq!((e.patches.len(), e.patches[0].offset), (1, 20));
        // Its FREFs and the signature go with it.
        let more: Vec<_> = e.more.iter().map(|(kind, id, data)| (kind.as_str(), *id, hex(data))).collect();
        assert_eq!(more, [
            ("ABCD", 0, "0141".to_string()),
            ("FREF", 128, "4150504c000000".to_string()),
            ("FREF", 129, "54455854000100".to_string()),
        ]);
        for wrong in [
            r#"BundleResource { signature: "ABCDE", about: "A", files: [("APPL", 128)] }"#,
            r#"BundleResource { signature: "ABCD", about: "A", files: [] }"#,
            r#"BundleResource { signature: "ABCD", about: "A", files: ["APPL"] }"#,
        ] {
            assert!(encode("BNDL", wrong).is_err(), "{wrong}");
        }
    }
}
