//! Binary resource data generation.
//!
//! This module converts Rust resource definitions directly to binary data
//! for use with macpak.

use syn::Expr;

/// Generate binary resource data for a resource.
pub fn generate_binary(type_code: &str, id: i16, expr: &Expr) -> Result<Vec<u8>, String> {
    match type_code {
        "MENU" => generate_menu_binary(id, expr),
        "MBAR" => generate_mbar_binary(expr),
        "DITL" => generate_ditl_binary(expr),
        "DLOG" => generate_dlog_binary(expr),
        "ALRT" => generate_alrt_binary(expr),
        "WIND" => generate_wind_binary(expr),
        "STR#" => generate_strn_binary(expr),
        "vers" => generate_vers_binary(expr),
        "ICON" => generate_icon_binary(),
        "ICN#" => generate_icn_mask_binary(),
        "icl8" => generate_icl8_binary(),
        "ics#" => generate_ics_binary(),
        "CNTL" => generate_cntl_binary(expr),
        _ => Err(format!("Unsupported resource type: {}", type_code)),
    }
}

// ============================================================================
// String and parsing utilities
// ============================================================================

/// Extract a string field from a macro body.
fn extract_string_field(expr: &Expr, field_name: &str) -> Result<String, String> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    if let Expr::Lit(lit) = &field.expr {
                        if let syn::Lit::Str(s) = &lit.lit {
                            return Ok(s.value());
                        }
                    }
                }
            }
        }
    }

    if let Expr::Macro(m) = expr {
        return extract_string_from_macro_body(&m.mac.tokens, field_name);
    }

    Err(format!("Could not extract '{}' field", field_name))
}

fn extract_string_from_macro_body(
    tokens: &proc_macro2::TokenStream,
    field_name: &str,
) -> Result<String, String> {
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == field_name {
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                            let lit_str = lit.to_string();
                            if lit_str.starts_with('"') && lit_str.ends_with('"') {
                                let inner = &lit_str[1..lit_str.len() - 1];
                                return Ok(unescape_string(inner));
                            }
                        }
                    }
                }
            }
        }
    }

    Err(format!("Could not extract '{}' field", field_name))
}

fn unescape_string(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => result.push('\n'),
                Some('r') => result.push('\r'),
                Some('t') => result.push('\t'),
                Some('\\') => result.push('\\'),
                Some('"') => result.push('"'),
                Some('x') => {
                    let mut hex = String::new();
                    if let Some(h1) = chars.next() {
                        hex.push(h1);
                    }
                    if let Some(h2) = chars.next() {
                        hex.push(h2);
                    }
                    if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                        result.push(byte as char);
                    }
                }
                Some(other) => {
                    result.push('\\');
                    result.push(other);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(c);
        }
    }

    result
}

fn extract_int_field(expr: &Expr, field_name: &str) -> Result<i64, String> {
    use crate::registry::lookup_resource_by_name;

    // Handle struct expressions
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    match &field.expr {
                        Expr::Lit(lit) => {
                            if let syn::Lit::Int(i) = &lit.lit {
                                return i.base10_parse().map_err(|e| e.to_string());
                            }
                        }
                        Expr::Path(path) => {
                            // Handle const reference like `ABOUT_ITEMS`
                            if let Some(ident) = path.path.get_ident() {
                                let name = ident.to_string();
                                if let Some(id) = lookup_resource_by_name(&name) {
                                    return Ok(id as i64);
                                }
                                return Err(format!(
                                    "Resource '{}' not found in registry. Make sure it is defined before this resource.",
                                    name
                                ));
                            }
                        }
                        Expr::MethodCall(call) => {
                            // Handle `ABOUT_ITEMS.get()` - extract the receiver
                            if call.method == "get" {
                                if let Expr::Path(path) = call.receiver.as_ref() {
                                    if let Some(ident) = path.path.get_ident() {
                                        let name = ident.to_string();
                                        if let Some(id) = lookup_resource_by_name(&name) {
                                            return Ok(id as i64);
                                        }
                                        return Err(format!(
                                            "Resource '{}' not found in registry. Make sure it is defined before this resource.",
                                            name
                                        ));
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // Handle macro expressions
    if let Expr::Macro(m) = expr {
        return extract_int_from_macro_body(&m.mac.tokens, field_name);
    }

    Err(format!("Could not extract '{}' field", field_name))
}

/// Extract an integer field from macro body tokens (e.g., ditl_id: 128 or ditl: ABOUT_ITEMS).
fn extract_int_from_macro_body(
    tokens: &proc_macro2::TokenStream,
    field_name: &str,
) -> Result<i64, String> {
    use crate::registry::lookup_resource_by_name;

    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == field_name {
                // Skip the colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        // Check what follows - could be a literal or an identifier
                        if let Some(next_token) = iter.next() {
                            match next_token {
                                proc_macro2::TokenTree::Literal(lit) => {
                                    let lit_str = lit.to_string();
                                    // Handle hex literals (0x...) and regular integers
                                    if let Some(hex_val) = lit_str.strip_prefix("0x") {
                                        if let Ok(val) = i64::from_str_radix(hex_val, 16) {
                                            return Ok(val);
                                        }
                                    } else if let Some(hex_val) = lit_str.strip_prefix("0X") {
                                        if let Ok(val) = i64::from_str_radix(hex_val, 16) {
                                            return Ok(val);
                                        }
                                    } else if let Ok(val) = lit_str.parse::<i64>() {
                                        return Ok(val);
                                    }
                                }
                                proc_macro2::TokenTree::Ident(const_name) => {
                                    // Look up the const name in the registry
                                    let name = const_name.to_string();
                                    if let Some(id) = lookup_resource_by_name(&name) {
                                        return Ok(id as i64);
                                    }
                                    return Err(format!(
                                        "Resource '{}' not found in registry. Make sure it is defined before this resource.",
                                        name
                                    ));
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    Err(format!(
        "Could not extract '{}' int field from macro",
        field_name
    ))
}

fn extract_array_field<'a>(expr: &'a Expr, field_name: &str) -> Result<Vec<&'a Expr>, String> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    if let Expr::Reference(r) = &field.expr {
                        if let Expr::Array(arr) = r.expr.as_ref() {
                            return Ok(arr.elems.iter().collect());
                        }
                    }
                }
            }
        }
    }
    Err(format!("Could not extract '{}' array field", field_name))
}

fn extract_rect_field(expr: &Expr, field_name: &str) -> Result<(i16, i16, i16, i16), String> {
    // Handle struct expressions
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    if let Expr::Call(call) = &field.expr {
                        let args: Vec<i16> = call
                            .args
                            .iter()
                            .filter_map(|arg| {
                                if let Expr::Lit(lit) = arg {
                                    if let syn::Lit::Int(i) = &lit.lit {
                                        return i.base10_parse().ok();
                                    }
                                }
                                None
                            })
                            .collect();
                        if args.len() == 4 {
                            return Ok((args[0], args[1], args[2], args[3]));
                        }
                    }
                }
            }
        }
    }

    // Handle macro expressions (e.g., alert! { bounds: [...], ... })
    if let Expr::Macro(m) = expr {
        return extract_rect_from_macro_body(&m.mac.tokens, field_name);
    }

    Err(format!("Could not extract '{}' rect field", field_name))
}

/// Extract a rect field from macro body tokens (e.g., bounds: [10, 20, 30, 40]).
fn extract_rect_from_macro_body(
    tokens: &proc_macro2::TokenStream,
    field_name: &str,
) -> Result<(i16, i16, i16, i16), String> {
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == field_name {
                // Skip the colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        // Expect a bracketed group [t, l, b, r]
                        if let Some(proc_macro2::TokenTree::Group(group)) = iter.next() {
                            if group.delimiter() == proc_macro2::Delimiter::Bracket {
                                let values = parse_int_list(&group.stream())?;
                                if values.len() == 4 {
                                    return Ok((values[0], values[1], values[2], values[3]));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Err(format!(
        "Could not extract '{}' rect field from macro",
        field_name
    ))
}

/// Parse a comma-separated list of integers from a token stream.
fn parse_int_list(tokens: &proc_macro2::TokenStream) -> Result<Vec<i16>, String> {
    let mut values = Vec::new();

    for token in tokens.clone().into_iter() {
        if let proc_macro2::TokenTree::Literal(lit) = token {
            let lit_str = lit.to_string();
            if let Ok(val) = lit_str.parse::<i16>() {
                values.push(val);
            }
        }
    }

    Ok(values)
}

fn extract_bool_field(expr: &Expr, field_name: &str) -> Option<bool> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    if let Expr::Lit(lit) = &field.expr {
                        if let syn::Lit::Bool(b) = &lit.lit {
                            return Some(b.value());
                        }
                    }
                }
            }
        }
    }
    None
}

/// Extract a dialog position field, returning the u16 position code.
///
/// Supports both ident (e.g., `AlertPositionMainScreen`) and path syntax
/// (e.g., `DialogPosition::AlertPositionMainScreen`).
fn extract_position_field(expr: &Expr, field_name: &str) -> Option<u16> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    // Handle path expressions like `DialogPosition::AlertPositionMainScreen`
                    if let Expr::Path(path) = &field.expr {
                        // Get the last segment (the actual position name)
                        if let Some(seg) = path.path.segments.last() {
                            return position_name_to_code(&seg.ident.to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

/// Convert a position constant name to its u16 code.
fn position_name_to_code(name: &str) -> Option<u16> {
    match name {
        "NoAutoCenter" => Some(0x0000),
        "AlertPositionMainScreen" => Some(0x300A),
        "CenterMainScreen" => Some(0x280A),
        "AlertPositionParentWindow" => Some(0xB00A),
        "AlertPositionParentWindowScreen" => Some(0x700A),
        _ => None,
    }
}

/// Convert a Unicode character to MacRoman encoding.
fn char_to_macroman(c: char) -> Option<u8> {
    let code = c as u32;
    if code < 0x80 {
        return Some(code as u8);
    }

    const UNICODE_TO_MACROMAN: &[(char, u8)] = &[
        ('\u{00A0}', 0xCA),
        ('¡', 0xC1),
        ('¢', 0xA2),
        ('£', 0xA3),
        ('¥', 0xB4),
        ('§', 0xA4),
        ('¨', 0xAC),
        ('©', 0xA9),
        ('ª', 0xBB),
        ('«', 0xC7),
        ('¬', 0xC2),
        ('®', 0xA8),
        ('°', 0xA1),
        ('±', 0xB1),
        ('µ', 0xB5),
        ('¶', 0xA6),
        ('»', 0xC8),
        ('¿', 0xC0),
        ('Ä', 0x80),
        ('Å', 0x81),
        ('Æ', 0xAE),
        ('Ç', 0x82),
        ('É', 0x83),
        ('Ñ', 0x84),
        ('Ö', 0x85),
        ('Ü', 0x86),
        ('ß', 0xA7),
        ('à', 0x88),
        ('á', 0x87),
        ('â', 0x89),
        ('ã', 0x8B),
        ('ä', 0x8A),
        ('å', 0x8C),
        ('æ', 0xBE),
        ('ç', 0x8D),
        ('è', 0x8F),
        ('é', 0x8E),
        ('ê', 0x90),
        ('ë', 0x91),
        ('ì', 0x93),
        ('í', 0x92),
        ('î', 0x94),
        ('ï', 0x95),
        ('ñ', 0x96),
        ('ò', 0x98),
        ('ó', 0x97),
        ('ô', 0x99),
        ('õ', 0x9B),
        ('ö', 0x9A),
        ('ù', 0x9D),
        ('ú', 0x9C),
        ('û', 0x9E),
        ('ü', 0x9F),
        ('†', 0xA0),
        ('•', 0xA5),
        ('™', 0xAA),
        ('…', 0xC9),
        ('–', 0xD0),
        ('—', 0xD1),
        ('"', 0xD2),
        ('"', 0xD3),
        ('\u{2018}', 0xD4),
        ('\u{2019}', 0xD5),
        ('\u{F8FF}', 0xF0), // Apple logo
    ];

    for &(ch, byte) in UNICODE_TO_MACROMAN {
        if ch == c {
            return Some(byte);
        }
    }
    None
}

/// Convert a string to MacRoman bytes.
fn string_to_macroman(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| char_to_macroman(c).unwrap_or(b'?'))
        .collect()
}

// ============================================================================
// Menu item parsing
// ============================================================================

/// A parsed menu item with optional enum variant association.
pub struct MenuItem {
    pub text: String,
    pub cmd_key: Option<char>,
    /// The enum variant path (e.g., "FileItem::New") if specified with `=> Variant`.
    pub enum_variant: Option<String>,
}

/// Extract menu items from a menu! macro expression.
///
/// This is used by the proc macro to generate `MenuItemLookup` implementations.
pub fn extract_menu_items_from_macro(expr: &Expr) -> Result<Vec<MenuItem>, String> {
    if let Expr::Macro(m) = expr {
        return parse_menu_items_from_tokens(&m.mac.tokens);
    }
    Err("Expected macro expression for menu items".to_string())
}

fn parse_menu_items_from_tokens(
    tokens: &proc_macro2::TokenStream,
) -> Result<Vec<MenuItem>, String> {
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "items" {
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        if let Some(proc_macro2::TokenTree::Group(group)) = iter.next() {
                            if group.delimiter() == proc_macro2::Delimiter::Bracket {
                                return parse_item_array(&group.stream());
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(Vec::new())
}

fn parse_item_array(tokens: &proc_macro2::TokenStream) -> Result<Vec<MenuItem>, String> {
    let mut items = Vec::new();
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        match &token {
            proc_macro2::TokenTree::Ident(ident) => {
                let name = ident.to_string();

                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.peek() {
                    if p.as_char() == '!' {
                        iter.next();

                        match name.as_str() {
                            "item" => {
                                if let Some(proc_macro2::TokenTree::Group(group)) = iter.next() {
                                    let mut item = parse_item_macro(&group.stream())?;
                                    // Check for `=> Variant` after the item macro
                                    item.enum_variant = parse_enum_variant(&mut iter);
                                    items.push(item);
                                }
                            }
                            "separator" => {
                                if let Some(proc_macro2::TokenTree::Group(_)) = iter.peek() {
                                    iter.next();
                                }
                                // Separators don't have enum variants - skip any `=> ...` that follows
                                // (though it would be an error to put one there)
                                items.push(MenuItem {
                                    text: "-".to_string(),
                                    cmd_key: None,
                                    enum_variant: None,
                                });
                            }
                            _ => {}
                        }
                    }
                }
            }
            proc_macro2::TokenTree::Punct(_) => {}
            _ => {}
        }
    }

    Ok(items)
}

/// Parse an optional `=> Variant::Path` after a menu item.
fn parse_enum_variant<I>(iter: &mut std::iter::Peekable<I>) -> Option<String>
where
    I: Iterator<Item = proc_macro2::TokenTree>,
{
    // Look for `=>` (two Punct tokens: '=' and '>')
    if let Some(proc_macro2::TokenTree::Punct(p)) = iter.peek() {
        if p.as_char() == '=' {
            iter.next(); // consume '='
            if let Some(proc_macro2::TokenTree::Punct(p2)) = iter.peek() {
                if p2.as_char() == '>' {
                    iter.next(); // consume '>'

                    // Now collect the path tokens (e.g., FileItem::New)
                    let mut path_parts = Vec::new();
                    while let Some(token) = iter.peek() {
                        match token {
                            proc_macro2::TokenTree::Ident(ident) => {
                                path_parts.push(ident.to_string());
                                iter.next();
                            }
                            proc_macro2::TokenTree::Punct(p) => {
                                let ch = p.as_char();
                                if ch == ':' {
                                    path_parts.push(":".to_string());
                                    iter.next();
                                } else if ch == ',' {
                                    // End of this item, but don't consume the comma
                                    break;
                                } else {
                                    break;
                                }
                            }
                            _ => break,
                        }
                    }

                    if !path_parts.is_empty() {
                        return Some(path_parts.join(""));
                    }
                }
            }
        }
    }
    None
}

fn parse_item_macro(tokens: &proc_macro2::TokenStream) -> Result<MenuItem, String> {
    let mut iter = tokens.clone().into_iter().peekable();
    let mut text = String::new();
    let mut cmd_key = None;

    if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
        let lit_str = lit.to_string();
        if lit_str.starts_with('"') && lit_str.ends_with('"') {
            text = unescape_string(&lit_str[1..lit_str.len() - 1]);
        }
    }

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "cmd" {
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                            let lit_str = lit.to_string();
                            if lit_str.starts_with('\'')
                                && lit_str.ends_with('\'')
                                && lit_str.len() == 3
                            {
                                cmd_key = Some(lit_str.chars().nth(1).unwrap());
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(MenuItem {
        text,
        cmd_key,
        enum_variant: None, // Will be filled in by parse_item_array
    })
}

// ============================================================================
// Resource generators
// ============================================================================

fn generate_menu_binary(id: i16, expr: &Expr) -> Result<Vec<u8>, String> {
    let title = extract_string_field(expr, "title")?;
    let items = extract_menu_items_from_macro(expr)?;

    let mut data = Vec::new();

    // Menu header
    data.extend_from_slice(&id.to_be_bytes()); // Menu ID
    data.extend_from_slice(&[0, 0, 0, 0]); // Width, Height (calculated by system)
    data.extend_from_slice(&[0, 0]); // defProc
    data.extend_from_slice(&[0, 0]); // reserved
    data.extend_from_slice(&0x7FFF_FFFFu32.to_be_bytes()); // enableFlags (all enabled)

    // Title (Pascal string)
    let title_bytes = string_to_macroman(&title);
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(&title_bytes);

    // Items
    for item in &items {
        let text_bytes = string_to_macroman(&item.text);
        data.push(text_bytes.len() as u8);
        data.extend_from_slice(&text_bytes);

        data.push(0); // Icon
        data.push(item.cmd_key.map(|c| c as u8).unwrap_or(0)); // Command key
        data.push(0); // Mark
        data.push(0); // Style
    }

    // End of items marker
    data.push(0);

    Ok(data)
}

fn generate_mbar_binary(expr: &Expr) -> Result<Vec<u8>, String> {
    let menus = extract_array_field(expr, "menus")?;

    let mut data = Vec::new();

    // Number of menus
    data.extend_from_slice(&(menus.len() as i16).to_be_bytes());

    // Menu IDs
    for menu_expr in menus {
        if let Expr::Lit(lit) = menu_expr {
            if let syn::Lit::Int(i) = &lit.lit {
                let menu_id: i16 = i.base10_parse().map_err(|e| e.to_string())?;
                data.extend_from_slice(&menu_id.to_be_bytes());
            }
        }
    }

    Ok(data)
}

fn generate_ditl_binary(expr: &Expr) -> Result<Vec<u8>, String> {
    // Handle macro expressions (dialog! { items: [...] })
    if let Expr::Macro(m) = expr {
        return generate_ditl_from_macro(&m.mac.tokens);
    }

    // Handle struct expressions (fallback)
    let items = extract_array_field(expr, "items")?;
    generate_ditl_from_items(items.into_iter())
}

fn generate_ditl_from_macro(tokens: &proc_macro2::TokenStream) -> Result<Vec<u8>, String> {
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "items" {
                // Skip the colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        // Expect a bracketed group [item!(...), item!(...)]
                        if let Some(proc_macro2::TokenTree::Group(group)) = iter.next() {
                            if group.delimiter() == proc_macro2::Delimiter::Bracket {
                                return parse_ditl_items_from_tokens(&group.stream());
                            }
                        }
                    }
                }
            }
        }
    }

    Err("Could not extract 'items' from dialog macro".to_string())
}

fn parse_ditl_items_from_tokens(tokens: &proc_macro2::TokenStream) -> Result<Vec<u8>, String> {
    let mut items: Vec<DitlItem> = Vec::new();
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            let name = ident.to_string();

            // Check for macro invocation (name!)
            if let Some(proc_macro2::TokenTree::Punct(p)) = iter.peek() {
                if p.as_char() == '!' {
                    iter.next(); // consume the '!'

                    // Get the macro body
                    if let Some(proc_macro2::TokenTree::Group(group)) = iter.next() {
                        let item = parse_ditl_item_macro(&name, &group.stream())?;
                        items.push(item);
                    }
                }
            }
        }
    }

    // Build binary data
    let mut data = Vec::new();

    // Item count minus 1
    data.extend_from_slice(&((items.len() as i16) - 1).to_be_bytes());

    for item in items {
        // Handle placeholder (4 bytes of 0)
        data.extend_from_slice(&[0, 0, 0, 0]);

        // Bounds rect (8 bytes)
        data.extend_from_slice(&item.bounds.0.to_be_bytes());
        data.extend_from_slice(&item.bounds.1.to_be_bytes());
        data.extend_from_slice(&item.bounds.2.to_be_bytes());
        data.extend_from_slice(&item.bounds.3.to_be_bytes());

        // Item type (1 byte)
        data.push(item.item_type);

        // Item data (pascal string: length byte + string bytes)
        data.extend_from_slice(&item.item_data);

        // DITL items require word alignment after the item data.
        // The data field is: 1 length byte + N data bytes.
        // According to the DITL format, if N (the data length, not including
        // the length byte itself) is odd, add a padding byte.
        // item_data[0] contains the length byte value N.
        let string_len = item.item_data.first().copied().unwrap_or(0) as usize;
        if string_len % 2 == 1 {
            data.push(0);
        }
    }

    Ok(data)
}

struct DitlItem {
    bounds: (i16, i16, i16, i16),
    item_type: u8,
    item_data: Vec<u8>,
}

fn parse_ditl_item_macro(
    macro_name: &str,
    tokens: &proc_macro2::TokenStream,
) -> Result<DitlItem, String> {
    // Parse bounds: [t, l, b, r]
    let bounds = extract_bounds_from_item_tokens(tokens)?;

    match macro_name {
        "button" => {
            let title = extract_title_from_item_tokens(tokens)?;
            let enabled = extract_enabled_from_item_tokens(tokens).unwrap_or(true);
            let item_type = if enabled { 4 } else { 4 + 128 };
            let title_bytes = string_to_macroman(&title);
            let mut item_data = vec![title_bytes.len() as u8];
            item_data.extend_from_slice(&title_bytes);
            Ok(DitlItem {
                bounds,
                item_type,
                item_data,
            })
        }
        "static_text" => {
            let text = extract_text_from_item_tokens(tokens)?;
            let item_type = 8 + 128; // disabled static text
            let text_bytes = string_to_macroman(&text);
            let mut item_data = vec![text_bytes.len() as u8];
            item_data.extend_from_slice(&text_bytes);
            Ok(DitlItem {
                bounds,
                item_type,
                item_data,
            })
        }
        "edit_text" => {
            let text = extract_text_from_item_tokens(tokens).unwrap_or_default();
            let item_type = 16; // enabled edit text
            let text_bytes = string_to_macroman(&text);
            let mut item_data = vec![text_bytes.len() as u8];
            item_data.extend_from_slice(&text_bytes);
            Ok(DitlItem {
                bounds,
                item_type,
                item_data,
            })
        }
        "checkbox" => {
            let title = extract_title_from_item_tokens(tokens)?;
            let enabled = extract_enabled_from_item_tokens(tokens).unwrap_or(true);
            let item_type = if enabled { 5 } else { 5 + 128 };
            let title_bytes = string_to_macroman(&title);
            let mut item_data = vec![title_bytes.len() as u8];
            item_data.extend_from_slice(&title_bytes);
            Ok(DitlItem {
                bounds,
                item_type,
                item_data,
            })
        }
        "radio" => {
            let title = extract_title_from_item_tokens(tokens)?;
            let enabled = extract_enabled_from_item_tokens(tokens).unwrap_or(true);
            let item_type = if enabled { 6 } else { 6 + 128 };
            let title_bytes = string_to_macroman(&title);
            let mut item_data = vec![title_bytes.len() as u8];
            item_data.extend_from_slice(&title_bytes);
            Ok(DitlItem {
                bounds,
                item_type,
                item_data,
            })
        }
        "icon" => {
            let icon_id = extract_id_from_item_tokens(tokens)?;
            let enabled = extract_enabled_from_item_tokens(tokens).unwrap_or(false);
            let item_type = if enabled { 32 } else { 32 + 128 };
            // Icon data is 2 bytes: resource ID
            let mut item_data = vec![0; 3]; // length byte + 2 bytes for ID
            item_data[0] = 2;
            item_data[1] = (icon_id >> 8) as u8;
            item_data[2] = icon_id as u8;
            Ok(DitlItem {
                bounds,
                item_type,
                item_data,
            })
        }
        "picture" => {
            let pict_id = extract_id_from_item_tokens(tokens)?;
            let enabled = extract_enabled_from_item_tokens(tokens).unwrap_or(false);
            let item_type = if enabled { 64 } else { 64 + 128 };
            // Picture data is 2 bytes: resource ID
            let mut item_data = vec![0; 3]; // length byte + 2 bytes for ID
            item_data[0] = 2;
            item_data[1] = (pict_id >> 8) as u8;
            item_data[2] = pict_id as u8;
            Ok(DitlItem {
                bounds,
                item_type,
                item_data,
            })
        }
        "user_item" => {
            let enabled = extract_enabled_from_item_tokens(tokens).unwrap_or(false);
            let item_type = if enabled { 0 } else { 0 + 128 };
            // User item has no data, just length byte of 0
            let item_data = vec![0];
            Ok(DitlItem {
                bounds,
                item_type,
                item_data,
            })
        }
        _ => Err(format!("Unknown dialog item macro: {}", macro_name)),
    }
}

fn extract_bounds_from_item_tokens(
    tokens: &proc_macro2::TokenStream,
) -> Result<(i16, i16, i16, i16), String> {
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "bounds" {
                // Skip the colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        // Expect a bracketed group [t, l, b, r]
                        if let Some(proc_macro2::TokenTree::Group(group)) = iter.next() {
                            if group.delimiter() == proc_macro2::Delimiter::Bracket {
                                let values = parse_int_list(&group.stream())?;
                                if values.len() == 4 {
                                    return Ok((values[0], values[1], values[2], values[3]));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Err("Could not extract bounds from dialog item".to_string())
}

fn extract_title_from_item_tokens(tokens: &proc_macro2::TokenStream) -> Result<String, String> {
    // Title comes after the bounds: button!(bounds: [...], "Title")
    let mut iter = tokens.clone().into_iter().peekable();
    let mut found_bounds = false;

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "bounds" {
                found_bounds = true;
            }
        }
        // After bounds, look for a string literal
        if found_bounds {
            if let proc_macro2::TokenTree::Literal(lit) = &token {
                let lit_str = lit.to_string();
                if lit_str.starts_with('"') && lit_str.ends_with('"') {
                    return Ok(unescape_string(&lit_str[1..lit_str.len() - 1]));
                }
            }
        }
    }

    Err("Could not extract title from dialog item".to_string())
}

fn extract_text_from_item_tokens(tokens: &proc_macro2::TokenStream) -> Result<String, String> {
    // Same as title for static_text
    extract_title_from_item_tokens(tokens)
}

fn extract_enabled_from_item_tokens(tokens: &proc_macro2::TokenStream) -> Option<bool> {
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "enabled" {
                // Skip the colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        if let Some(proc_macro2::TokenTree::Ident(val)) = iter.next() {
                            return Some(val.to_string() == "true");
                        }
                    }
                }
            }
        }
    }

    None
}

fn extract_id_from_item_tokens(tokens: &proc_macro2::TokenStream) -> Result<i16, String> {
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "id" {
                // Skip the colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                            let lit_str = lit.to_string();
                            if let Ok(val) = lit_str.parse::<i16>() {
                                return Ok(val);
                            }
                        }
                    }
                }
            }
        }
    }

    Err("Could not extract id from dialog item".to_string())
}

fn generate_ditl_from_items<'a>(items: impl Iterator<Item = &'a Expr>) -> Result<Vec<u8>, String> {
    let items: Vec<_> = items.collect();
    let mut data = Vec::new();

    // Item count minus 1
    data.extend_from_slice(&((items.len() as i16) - 1).to_be_bytes());

    for item_expr in items {
        // Handle placeholder (4 bytes of 0)
        data.extend_from_slice(&[0, 0, 0, 0]);

        // Extract bounds and type
        let (bounds, item_type, item_data) = parse_dialog_item(item_expr)?;

        // Bounds rect (8 bytes)
        data.extend_from_slice(&bounds.0.to_be_bytes());
        data.extend_from_slice(&bounds.1.to_be_bytes());
        data.extend_from_slice(&bounds.2.to_be_bytes());
        data.extend_from_slice(&bounds.3.to_be_bytes());

        // Item type (1 byte)
        data.push(item_type);

        // Item data (pascal string: length byte + string bytes)
        data.extend_from_slice(&item_data);

        // DITL items require word alignment after the item data.
        // If the data length (not including the length byte) is odd, add padding.
        let string_len = item_data.first().copied().unwrap_or(0) as usize;
        if string_len % 2 == 1 {
            data.push(0);
        }
    }

    Ok(data)
}

fn parse_dialog_item(expr: &Expr) -> Result<((i16, i16, i16, i16), u8, Vec<u8>), String> {
    if let Expr::Struct(s) = expr {
        let path_str = s
            .path
            .segments
            .last()
            .map(|seg| seg.ident.to_string())
            .unwrap_or_default();

        let bounds = extract_rect_field(expr, "bounds")?;

        match path_str.as_str() {
            "Button" => {
                let title = extract_string_field(expr, "title")?;
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(true);
                let item_type = if enabled { 4 } else { 4 + 128 };
                let title_bytes = string_to_macroman(&title);
                let mut item_data = vec![title_bytes.len() as u8];
                item_data.extend_from_slice(&title_bytes);
                Ok((bounds, item_type, item_data))
            }
            "CheckBox" => {
                let title = extract_string_field(expr, "title")?;
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(true);
                let item_type = if enabled { 5 } else { 5 + 128 };
                let title_bytes = string_to_macroman(&title);
                let mut item_data = vec![title_bytes.len() as u8];
                item_data.extend_from_slice(&title_bytes);
                Ok((bounds, item_type, item_data))
            }
            "RadioButton" => {
                let title = extract_string_field(expr, "title")?;
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(true);
                let item_type = if enabled { 6 } else { 6 + 128 };
                let title_bytes = string_to_macroman(&title);
                let mut item_data = vec![title_bytes.len() as u8];
                item_data.extend_from_slice(&title_bytes);
                Ok((bounds, item_type, item_data))
            }
            "StaticText" => {
                let text = extract_string_field(expr, "text")?;
                let item_type = 8 + 128;
                let text_bytes = string_to_macroman(&text);
                let mut item_data = vec![text_bytes.len() as u8];
                item_data.extend_from_slice(&text_bytes);
                Ok((bounds, item_type, item_data))
            }
            "EditText" => {
                let text = extract_string_field(expr, "text")?;
                let item_type = 16;
                let text_bytes = string_to_macroman(&text);
                let mut item_data = vec![text_bytes.len() as u8];
                item_data.extend_from_slice(&text_bytes);
                Ok((bounds, item_type, item_data))
            }
            "Icon" => {
                let icon_id = extract_int_field(expr, "icon_id")? as i16;
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(false);
                let item_type = if enabled { 32 } else { 32 + 128 };
                let mut item_data = Vec::new();
                item_data.extend_from_slice(&icon_id.to_be_bytes());
                Ok((bounds, item_type, item_data))
            }
            "Picture" => {
                let pict_id = extract_int_field(expr, "pict_id")? as i16;
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(false);
                let item_type = if enabled { 64 } else { 64 + 128 };
                let mut item_data = Vec::new();
                item_data.extend_from_slice(&pict_id.to_be_bytes());
                Ok((bounds, item_type, item_data))
            }
            "UserItem" => {
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(false);
                let item_type = if enabled { 0 } else { 128 };
                Ok((bounds, item_type, vec![0]))
            }
            _ => Err(format!("Unknown dialog item type: {}", path_str)),
        }
    } else {
        Err("Expected struct expression for dialog item".to_string())
    }
}

fn generate_dlog_binary(expr: &Expr) -> Result<Vec<u8>, String> {
    let bounds = extract_rect_field(expr, "bounds")?;
    let title = extract_string_field(expr, "title")?;
    let proc_id = extract_int_field(expr, "proc_id")? as i16;
    let visible = extract_bool_field(expr, "visible").unwrap_or(true);
    let go_away = extract_bool_field(expr, "go_away").unwrap_or(false);
    // Try "ditl" first (type-safe const reference), then "ditl_id" (raw i16)
    // If "ditl" returns a registry error, propagate it; only fall back to "ditl_id" if field not found
    let ditl_id = match extract_int_field(expr, "ditl") {
        Ok(id) => id,
        Err(e) if e.contains("not found in registry") => return Err(e),
        Err(_) => extract_int_field(expr, "ditl_id")?,
    } as i16;
    // Optional position field for System 7+ auto-positioning
    // Default: CenterMainScreen (0x280A)
    let position = extract_position_field(expr, "position").unwrap_or(0x280A);

    let mut data = Vec::new();

    // Bounds
    data.extend_from_slice(&bounds.0.to_be_bytes());
    data.extend_from_slice(&bounds.1.to_be_bytes());
    data.extend_from_slice(&bounds.2.to_be_bytes());
    data.extend_from_slice(&bounds.3.to_be_bytes());

    // procID
    data.extend_from_slice(&proc_id.to_be_bytes());

    // visible
    data.extend_from_slice(&(if visible { 0xFF00u16 } else { 0u16 }).to_be_bytes());

    // goAwayFlag
    data.extend_from_slice(&(if go_away { 0x0100u16 } else { 0u16 }).to_be_bytes());

    // refCon
    data.extend_from_slice(&0i32.to_be_bytes());

    // DITL ID
    data.extend_from_slice(&ditl_id.to_be_bytes());

    // Title (Pascal string)
    let title_bytes = string_to_macroman(&title);
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(&title_bytes);

    // Extended DLOG: positioning code (System 7+)
    data.extend_from_slice(&position.to_be_bytes());

    Ok(data)
}

fn generate_alrt_binary(expr: &Expr) -> Result<Vec<u8>, String> {
    let bounds = extract_rect_field(expr, "bounds")?;
    // Try "ditl" first (type-safe const reference), then "ditl_id" (raw i16)
    // If "ditl" returns a registry error, propagate it; only fall back to "ditl_id" if field not found
    let ditl_id = match extract_int_field(expr, "ditl") {
        Ok(id) => id,
        Err(e) if e.contains("not found in registry") => return Err(e),
        Err(_) => extract_int_field(expr, "ditl_id")?,
    } as i16;
    // Optional position field for System 7+ auto-positioning
    // Default: AlertPositionMainScreen (0x300A)
    let position = extract_position_field(expr, "position").unwrap_or(0x300A);

    let mut data = Vec::with_capacity(14);

    // Bounds
    data.extend_from_slice(&bounds.0.to_be_bytes());
    data.extend_from_slice(&bounds.1.to_be_bytes());
    data.extend_from_slice(&bounds.2.to_be_bytes());
    data.extend_from_slice(&bounds.3.to_be_bytes());

    // DITL ID
    data.extend_from_slice(&ditl_id.to_be_bytes());

    // Stages (default: 0x5555 - beep on all stages)
    data.extend_from_slice(&0x5555u16.to_be_bytes());

    // Extended ALRT: positioning code (System 7+)
    data.extend_from_slice(&position.to_be_bytes());

    Ok(data)
}

fn generate_wind_binary(expr: &Expr) -> Result<Vec<u8>, String> {
    let bounds = extract_rect_field(expr, "bounds")?;
    let title = extract_string_field(expr, "title")?;
    let proc_id = extract_window_proc(expr)?;
    let visible = extract_bool_field(expr, "visible").unwrap_or(true);
    let go_away = extract_bool_field(expr, "go_away").unwrap_or(true);

    let mut data = Vec::new();

    // Bounds
    data.extend_from_slice(&bounds.0.to_be_bytes());
    data.extend_from_slice(&bounds.1.to_be_bytes());
    data.extend_from_slice(&bounds.2.to_be_bytes());
    data.extend_from_slice(&bounds.3.to_be_bytes());

    // procID
    data.extend_from_slice(&proc_id.to_be_bytes());

    // visible
    data.extend_from_slice(&(if visible { 0xFF00u16 } else { 0u16 }).to_be_bytes());

    // goAwayFlag
    data.extend_from_slice(&(if go_away { 0x0100u16 } else { 0u16 }).to_be_bytes());

    // refCon
    data.extend_from_slice(&0i32.to_be_bytes());

    // Title (Pascal string)
    let title_bytes = string_to_macroman(&title);
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(&title_bytes);

    Ok(data)
}

fn extract_window_proc(expr: &Expr) -> Result<i16, String> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == "proc_id" {
                    if let Expr::Path(p) = &field.expr {
                        let variant = p
                            .path
                            .segments
                            .last()
                            .map(|seg| seg.ident.to_string())
                            .unwrap_or_default();
                        return match variant.as_str() {
                            "Document" => Ok(0),
                            "DBox" => Ok(1),
                            "PlainDBox" => Ok(2),
                            "AltDBox" => Ok(3),
                            "NoGrowDoc" => Ok(4),
                            "MovableDBox" => Ok(5),
                            "ZoomDoc" => Ok(8),
                            "ZoomNoGrow" => Ok(12),
                            "RDoc" => Ok(16),
                            _ => Err(format!("Unknown WindowProc variant: {}", variant)),
                        };
                    }
                }
            }
        }
    }
    Err("Could not extract proc_id field".to_string())
}

fn generate_strn_binary(expr: &Expr) -> Result<Vec<u8>, String> {
    let strings = extract_array_field(expr, "strings")?;

    let mut data = Vec::new();

    // String count
    data.extend_from_slice(&(strings.len() as i16).to_be_bytes());

    // Strings (Pascal strings)
    for string_expr in strings {
        if let Expr::Lit(lit) = string_expr {
            if let syn::Lit::Str(s) = &lit.lit {
                let text = s.value();
                let text_bytes = string_to_macroman(&text);
                data.push(text_bytes.len() as u8);
                data.extend_from_slice(&text_bytes);
            }
        }
    }

    Ok(data)
}

fn generate_vers_binary(expr: &Expr) -> Result<Vec<u8>, String> {
    let major = extract_int_field(expr, "major")? as u8;
    let minor = extract_int_field(expr, "minor")? as u8;
    let patch = extract_int_field(expr, "patch").unwrap_or(0) as u8;
    let stage = extract_release_stage(expr)?;
    let short_string = extract_string_field(expr, "short_string")?;
    let long_string = extract_string_field(expr, "long_string")?;

    let mut data = Vec::new();

    // Major version (BCD)
    data.push(major);
    // Minor.patch (BCD)
    data.push((minor << 4) | (patch & 0x0F));
    // Stage
    data.push(stage);
    // Non-release version
    data.push(0);
    // Region (USA = 0)
    data.extend_from_slice(&0u16.to_be_bytes());

    // Short version string (Pascal)
    let short_bytes = string_to_macroman(&short_string);
    data.push(short_bytes.len() as u8);
    data.extend_from_slice(&short_bytes);

    // Long version string (Pascal)
    let long_bytes = string_to_macroman(&long_string);
    data.push(long_bytes.len() as u8);
    data.extend_from_slice(&long_bytes);

    Ok(data)
}

fn extract_release_stage(expr: &Expr) -> Result<u8, String> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == "stage" {
                    if let Expr::Path(p) = &field.expr {
                        let variant = p
                            .path
                            .segments
                            .last()
                            .map(|seg| seg.ident.to_string())
                            .unwrap_or_default();
                        return match variant.as_str() {
                            "Development" => Ok(0x20),
                            "Alpha" => Ok(0x40),
                            "Beta" => Ok(0x60),
                            "Release" => Ok(0x80),
                            _ => Err(format!("Unknown ReleaseStage: {}", variant)),
                        };
                    }
                }
            }
        }
    }
    Err("Could not extract stage field".to_string())
}

fn generate_icon_binary() -> Result<Vec<u8>, String> {
    // 32x32 1-bit icon = 128 bytes
    Ok(vec![0; 128])
}

fn generate_icn_mask_binary() -> Result<Vec<u8>, String> {
    // ICN# = 128 bytes icon + 128 bytes mask = 256 bytes
    Ok(vec![0; 256])
}

fn generate_icl8_binary() -> Result<Vec<u8>, String> {
    // 32x32 8-bit icon = 1024 bytes
    Ok(vec![0; 1024])
}

fn generate_ics_binary() -> Result<Vec<u8>, String> {
    // ics# = 32 bytes icon + 32 bytes mask = 64 bytes
    Ok(vec![0; 64])
}

/// Generate binary data for a CNTL (control template) resource.
///
/// CNTL resource format (22 bytes minimum + title string):
/// - Bounds rect: 8 bytes (top, left, bottom, right as i16)
/// - Value: 2 bytes (i16) - initial value, for popup = initial menu item
/// - Visible: 2 bytes (i16) - 0 = invisible, 255 = visible
/// - Max: 2 bytes (i16) - for popup = title width (0 = variable)
/// - Min: 2 bytes (i16) - for popup = menu resource ID
/// - ProcID: 2 bytes (i16) - control procedure ID (1008 for popup)
/// - RefCon: 4 bytes (i32) - for popup = (menuID << 16) | flags
/// - Title: Pascal string - control title
fn generate_cntl_binary(expr: &Expr) -> Result<Vec<u8>, String> {
    let bounds = extract_rect_field(expr, "bounds")?;
    let value = extract_int_field(expr, "value").unwrap_or(1) as i16;
    let visible = extract_bool_field(expr, "visible").unwrap_or(true);
    let max = extract_int_field(expr, "max").unwrap_or(0) as i16;
    let min = extract_int_field(expr, "min").unwrap_or(0) as i16;
    let proc_id = extract_int_field(expr, "proc_id")? as i16;
    let ref_con = extract_int_field(expr, "ref_con").unwrap_or(0) as i32;
    let title = extract_string_field(expr, "title").unwrap_or_default();

    let mut data = Vec::new();

    // Bounds rect (8 bytes)
    data.extend_from_slice(&bounds.0.to_be_bytes());
    data.extend_from_slice(&bounds.1.to_be_bytes());
    data.extend_from_slice(&bounds.2.to_be_bytes());
    data.extend_from_slice(&bounds.3.to_be_bytes());

    // Value (2 bytes)
    data.extend_from_slice(&value.to_be_bytes());

    // Visible (byte + fill byte) - matches CNTL resource format from Controls.r:
    //   byte invisible, visible;   /* invisible=0, visible=1 */
    //   fill byte;                 /* padding */
    let visible_byte: u8 = if visible { 1 } else { 0 };
    data.push(visible_byte);
    data.push(0); // fill byte

    // Max (2 bytes)
    data.extend_from_slice(&max.to_be_bytes());

    // Min (2 bytes)
    data.extend_from_slice(&min.to_be_bytes());

    // ProcID (2 bytes)
    data.extend_from_slice(&proc_id.to_be_bytes());

    // RefCon (4 bytes)
    data.extend_from_slice(&ref_con.to_be_bytes());

    // Title (Pascal string)
    let title_bytes = string_to_macroman(&title);
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(&title_bytes);

    Ok(data)
}
