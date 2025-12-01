//! Rez format code generation.
//!
//! This module converts Rust resource definitions to Apple Rez format
//! for compilation into resource forks.

use syn::Expr;

/// Generate Rez output for a resource.
pub fn generate_rez(type_code: &str, id: i16, expr: &Expr) -> Result<String, String> {
    match type_code {
        "MENU" => generate_menu_rez(id, expr),
        "MBAR" => generate_mbar_rez(id, expr),
        "DITL" => generate_ditl_rez(id, expr),
        "DLOG" => generate_dlog_rez(id, expr),
        "ALRT" => generate_alrt_rez(id, expr),
        "WIND" => generate_wind_rez(id, expr),
        "STR#" => generate_strn_rez(id, expr),
        "vers" => generate_vers_rez(id, expr),
        "ICON" => generate_icon_rez(id, expr),
        "ICN#" => generate_icn_mask_rez(id, expr),
        "icl8" => generate_icl8_rez(id, expr),
        "ics#" => generate_ics_rez(id, expr),
        _ => Err(format!("Unsupported resource type: {}", type_code)),
    }
}

/// Extract the inner token stream from a macro call like `menu! { ... }` or `menu! [ ... ]`.
fn extract_macro_body(expr: &Expr) -> Result<proc_macro2::TokenStream, String> {
    if let Expr::Macro(m) = expr {
        return Ok(m.mac.tokens.clone());
    }
    Err("Expected macro call expression (like menu! { ... })".to_string())
}

/// Extract a string literal from a field in either:
/// - A struct expression (MenuResource { title: "...", ... })
/// - A macro body (title: "...", items: [...])
fn extract_string_field(expr: &Expr, field_name: &str) -> Result<String, String> {
    // First, try direct struct expression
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

    // Try parsing from macro body
    if let Expr::Macro(m) = expr {
        return extract_string_from_macro_body(&m.mac.tokens, field_name);
    }

    Err(format!("Could not extract '{}' field", field_name))
}

/// Extract a string field from macro body tokens like: title: "File", items: [...]
fn extract_string_from_macro_body(
    tokens: &proc_macro2::TokenStream,
    field_name: &str,
) -> Result<String, String> {
    use quote::ToTokens;

    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        // Look for `field_name:`
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == field_name {
                // Skip the colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        // Get the value
                        if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
                            let lit_str = lit.to_string();
                            // Remove quotes
                            if lit_str.starts_with('"') && lit_str.ends_with('"') {
                                let inner = &lit_str[1..lit_str.len() - 1];
                                // Handle escape sequences
                                return Ok(unescape_string(inner));
                            }
                        }
                    }
                }
            }
        }
    }

    Err(format!(
        "Could not extract '{}' field from macro body",
        field_name
    ))
}

/// Unescape string escape sequences like \x14, \n, etc.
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
                    // Hex escape: \xNN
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

/// Extract an integer literal from a field.
fn extract_int_field(expr: &Expr, field_name: &str) -> Result<i64, String> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    if let Expr::Lit(lit) = &field.expr {
                        if let syn::Lit::Int(i) = &lit.lit {
                            return i.base10_parse().map_err(|e| e.to_string());
                        }
                    }
                }
            }
        }
    }
    Err(format!("Could not extract '{}' field", field_name))
}

/// Extract an array of items from a reference expression or macro body.
fn extract_array_field<'a>(expr: &'a Expr, field_name: &str) -> Result<Vec<&'a Expr>, String> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    // The field is &[...], so unwrap the reference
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

/// Parse menu items from a macro body's items: [...] array
fn extract_menu_items_from_macro(expr: &Expr) -> Result<Vec<MenuItem>, String> {
    if let Expr::Macro(m) = expr {
        return parse_menu_items_from_tokens(&m.mac.tokens);
    }
    Err("Expected macro expression for menu items".to_string())
}

/// A parsed menu item for Rez generation.
struct MenuItem {
    text: String,
    cmd_key: Option<char>,
}

impl MenuItem {
    fn is_separator(&self) -> bool {
        self.text == "-"
    }
}

/// Parse menu items from tokens like: items: [item!("New", cmd: 'N'), separator!(), ...]
fn parse_menu_items_from_tokens(
    tokens: &proc_macro2::TokenStream,
) -> Result<Vec<MenuItem>, String> {
    let mut items = Vec::new();

    // Find the `items:` field and extract the array contents
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "items" {
                // Skip the colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        // Get the array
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

    Ok(items)
}

/// Parse an array of item!(...) and separator!() calls
fn parse_item_array(tokens: &proc_macro2::TokenStream) -> Result<Vec<MenuItem>, String> {
    let mut items = Vec::new();
    let mut iter = tokens.clone().into_iter().peekable();

    while let Some(token) = iter.next() {
        match &token {
            proc_macro2::TokenTree::Ident(ident) => {
                let name = ident.to_string();

                // Check for ! after the ident
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.peek() {
                    if p.as_char() == '!' {
                        iter.next(); // consume !

                        match name.as_str() {
                            "item" => {
                                // Get the arguments group
                                if let Some(proc_macro2::TokenTree::Group(group)) = iter.next() {
                                    let item = parse_item_macro(&group.stream())?;
                                    items.push(item);
                                }
                            }
                            "separator" => {
                                // separator!() - might have empty parens
                                if let Some(proc_macro2::TokenTree::Group(_)) = iter.peek() {
                                    iter.next(); // consume empty group
                                }
                                items.push(MenuItem {
                                    text: "-".to_string(),
                                    cmd_key: None,
                                });
                            }
                            _ => {}
                        }
                    }
                }
            }
            // Skip commas
            proc_macro2::TokenTree::Punct(_) => {}
            _ => {}
        }
    }

    Ok(items)
}

/// Parse item!("text") or item!("text", cmd: 'X')
fn parse_item_macro(tokens: &proc_macro2::TokenStream) -> Result<MenuItem, String> {
    let mut iter = tokens.clone().into_iter().peekable();
    let mut text = String::new();
    let mut cmd_key = None;

    // First token should be the text literal
    if let Some(proc_macro2::TokenTree::Literal(lit)) = iter.next() {
        let lit_str = lit.to_string();
        if lit_str.starts_with('"') && lit_str.ends_with('"') {
            text = unescape_string(&lit_str[1..lit_str.len() - 1]);
        }
    }

    // Look for cmd: 'X'
    while let Some(token) = iter.next() {
        if let proc_macro2::TokenTree::Ident(ident) = &token {
            if ident.to_string() == "cmd" {
                // Skip colon
                if let Some(proc_macro2::TokenTree::Punct(p)) = iter.next() {
                    if p.as_char() == ':' {
                        // Get the char literal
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

    Ok(MenuItem { text, cmd_key })
}

/// Convert a string to MacRoman hex bytes for Rez.
fn string_to_hex(s: &str) -> String {
    let mut bytes = Vec::new();
    for c in s.chars() {
        let byte = char_to_macroman(c).unwrap_or(b'?');
        bytes.push(byte);
    }
    bytes_to_hex(&bytes)
}

/// Convert a string to Pascal string hex (length byte + data).
fn string_to_pascal_hex(s: &str) -> String {
    let mut bytes = Vec::new();
    let macroman: Vec<u8> = s
        .chars()
        .map(|c| char_to_macroman(c).unwrap_or(b'?'))
        .collect();
    bytes.push(macroman.len() as u8);
    bytes.extend_from_slice(&macroman);
    bytes_to_hex(&bytes)
}

/// Convert bytes to Rez hex string format.
fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .chunks(2)
        .map(|chunk| chunk.join(""))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Convert a Unicode character to MacRoman.
fn char_to_macroman(c: char) -> Option<u8> {
    let code = c as u32;
    if code < 0x80 {
        return Some(code as u8);
    }
    // Lookup table for extended characters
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
        ('¯', 0xF8),
        ('°', 0xA1),
        ('±', 0xB1),
        ('´', 0xAB),
        ('µ', 0xB5),
        ('¶', 0xA6),
        ('·', 0xE1),
        ('¸', 0xFC),
        ('º', 0xBC),
        ('»', 0xC8),
        ('¿', 0xC0),
        ('À', 0xCB),
        ('Á', 0xE7),
        ('Â', 0xE5),
        ('Ã', 0xCC),
        ('Ä', 0x80),
        ('Å', 0x81),
        ('Æ', 0xAE),
        ('Ç', 0x82),
        ('È', 0xE9),
        ('É', 0x83),
        ('Ê', 0xE6),
        ('Ë', 0xE8),
        ('Ì', 0xED),
        ('Í', 0xEA),
        ('Î', 0xEB),
        ('Ï', 0xEC),
        ('Ñ', 0x84),
        ('Ò', 0xF1),
        ('Ó', 0xEE),
        ('Ô', 0xEF),
        ('Õ', 0xCD),
        ('Ö', 0x85),
        ('Ø', 0xAF),
        ('Ù', 0xF4),
        ('Ú', 0xF2),
        ('Û', 0xF3),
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
        ('÷', 0xD6),
        ('ø', 0xBF),
        ('ù', 0x9D),
        ('ú', 0x9C),
        ('û', 0x9E),
        ('ü', 0x9F),
        ('ÿ', 0xD8),
        ('Ÿ', 0xD9),
        ('Œ', 0xCE),
        ('œ', 0xCF),
        ('ƒ', 0xC4),
        ('ˆ', 0xF6),
        ('˘', 0xF9),
        ('˙', 0xFA),
        ('˚', 0xFB),
        ('˛', 0xFE),
        ('˜', 0xF7),
        ('˝', 0xFD),
        ('π', 0xB9),
        ('Ω', 0xBD),
        ('–', 0xD0),
        ('—', 0xD1),
        ('\u{2018}', 0xD4),
        ('\u{2019}', 0xD5),
        ('‚', 0xE2),
        ('"', 0xD2),
        ('"', 0xD3),
        ('„', 0xE3),
        ('†', 0xA0),
        ('‡', 0xE0),
        ('•', 0xA5),
        ('…', 0xC9),
        ('‰', 0xE4),
        ('‹', 0xDC),
        ('›', 0xDD),
        ('€', 0xDB),
        ('™', 0xAA),
        ('∂', 0xB6),
        ('∆', 0xC6),
        ('∏', 0xB8),
        ('∑', 0xB7),
        ('√', 0xC3),
        ('∞', 0xB0),
        ('∫', 0xBA),
        ('≈', 0xC5),
        ('≠', 0xAD),
        ('≤', 0xB2),
        ('≥', 0xB3),
        ('◊', 0xD7),
        ('\u{FB01}', 0xDE),
        ('\u{FB02}', 0xDF),
        ('\u{F8FF}', 0xF0),
        ('ı', 0xF5),
        ('ˇ', 0xFF),
        ('⁄', 0xDA),
    ];

    for &(ch, byte) in UNICODE_TO_MACROMAN {
        if ch == c {
            return Some(byte);
        }
    }
    None
}

// ============================================================================
// Resource-specific generators
// ============================================================================

fn generate_menu_rez(id: i16, expr: &Expr) -> Result<String, String> {
    let title = extract_string_field(expr, "title")?;

    // Parse items from macro body
    let items = extract_menu_items_from_macro(expr)?;

    let mut output = format!("data 'MENU' ({}) {{\n", id);

    // Menu header
    let mut data = Vec::new();
    data.extend_from_slice(&(id as i16).to_be_bytes()); // Menu ID
    data.extend_from_slice(&[0, 0, 0, 0]); // Width, Height (calculated)
    data.extend_from_slice(&[0, 0]); // defProc
    data.extend_from_slice(&[0, 0]); // reserved
    data.extend_from_slice(&0x7FFF_FFFFu32.to_be_bytes()); // enableFlags

    // Title (Pascal string)
    let title_bytes: Vec<u8> = title
        .chars()
        .map(|c| char_to_macroman(c).unwrap_or(b'?'))
        .collect();
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(&title_bytes);

    // Items
    for item in &items {
        // Item text (Pascal string)
        let text_bytes: Vec<u8> = item
            .text
            .chars()
            .map(|c| char_to_macroman(c).unwrap_or(b'?'))
            .collect();
        data.push(text_bytes.len() as u8);
        data.extend_from_slice(&text_bytes);

        // Icon (0)
        data.push(0);

        // Command key
        let cmd_key = item.cmd_key.map(|c| c as u8).unwrap_or(0);
        data.push(cmd_key);

        // Mark (0)
        data.push(0);

        // Style (0)
        data.push(0);
    }

    // End of items marker
    data.push(0);

    // Format as hex lines
    for chunk in data.chunks(16) {
        output.push_str(&format!("    $\"{}\"\n", bytes_to_hex(chunk)));
    }

    output.push_str("};\n");
    Ok(output)
}

fn extract_cmd_key(expr: &Expr) -> Option<u8> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == "cmd_key" {
                    // It's Option<char>, so check for Some
                    if let Expr::Call(call) = &field.expr {
                        if let Expr::Path(p) = call.func.as_ref() {
                            if p.path.is_ident("Some") {
                                if let Some(arg) = call.args.first() {
                                    if let Expr::Lit(lit) = arg {
                                        if let syn::Lit::Char(c) = &lit.lit {
                                            return Some(c.value() as u8);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn generate_mbar_rez(id: i16, expr: &Expr) -> Result<String, String> {
    let menus = extract_array_field(expr, "menus")?;

    let mut output = format!("data 'MBAR' ({}) {{\n", id);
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

    for chunk in data.chunks(16) {
        output.push_str(&format!("    $\"{}\"\n", bytes_to_hex(chunk)));
    }

    output.push_str("};\n");
    Ok(output)
}

fn generate_ditl_rez(id: i16, expr: &Expr) -> Result<String, String> {
    let items = extract_array_field(expr, "items")?;

    let mut output = format!("data 'DITL' ({}) {{\n", id);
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

        // Item type
        data.push(item_type);

        // Item data (Pascal string or other)
        data.extend_from_slice(&item_data);
    }

    for chunk in data.chunks(16) {
        output.push_str(&format!("    $\"{}\"\n", bytes_to_hex(chunk)));
    }

    output.push_str("};\n");
    Ok(output)
}

fn parse_dialog_item(expr: &Expr) -> Result<((i16, i16, i16, i16), u8, Vec<u8>), String> {
    // Dialog items are enum variants
    if let Expr::Struct(s) = expr {
        let path_str = s
            .path
            .segments
            .last()
            .map(|seg| seg.ident.to_string())
            .unwrap_or_default();

        // Extract bounds
        let bounds = extract_rect_field(expr, "bounds")?;

        match path_str.as_str() {
            "Button" => {
                let title = extract_string_field(expr, "title")?;
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(true);
                let item_type = if enabled { 4 } else { 4 + 128 };
                let mut item_data = Vec::new();
                let title_bytes: Vec<u8> = title
                    .chars()
                    .map(|c| char_to_macroman(c).unwrap_or(b'?'))
                    .collect();
                item_data.push(title_bytes.len() as u8);
                item_data.extend_from_slice(&title_bytes);
                Ok((bounds, item_type, item_data))
            }
            "CheckBox" => {
                let title = extract_string_field(expr, "title")?;
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(true);
                let item_type = if enabled { 5 } else { 5 + 128 };
                let mut item_data = Vec::new();
                let title_bytes: Vec<u8> = title
                    .chars()
                    .map(|c| char_to_macroman(c).unwrap_or(b'?'))
                    .collect();
                item_data.push(title_bytes.len() as u8);
                item_data.extend_from_slice(&title_bytes);
                Ok((bounds, item_type, item_data))
            }
            "RadioButton" => {
                let title = extract_string_field(expr, "title")?;
                let enabled = extract_bool_field(expr, "enabled").unwrap_or(true);
                let item_type = if enabled { 6 } else { 6 + 128 };
                let mut item_data = Vec::new();
                let title_bytes: Vec<u8> = title
                    .chars()
                    .map(|c| char_to_macroman(c).unwrap_or(b'?'))
                    .collect();
                item_data.push(title_bytes.len() as u8);
                item_data.extend_from_slice(&title_bytes);
                Ok((bounds, item_type, item_data))
            }
            "StaticText" => {
                let text = extract_string_field(expr, "text")?;
                let item_type = 8 + 128; // Static text is usually disabled
                let mut item_data = Vec::new();
                let text_bytes: Vec<u8> = text
                    .chars()
                    .map(|c| char_to_macroman(c).unwrap_or(b'?'))
                    .collect();
                item_data.push(text_bytes.len() as u8);
                item_data.extend_from_slice(&text_bytes);
                Ok((bounds, item_type, item_data))
            }
            "EditText" => {
                let text = extract_string_field(expr, "text")?;
                let item_type = 16; // Edit text is enabled
                let mut item_data = Vec::new();
                let text_bytes: Vec<u8> = text
                    .chars()
                    .map(|c| char_to_macroman(c).unwrap_or(b'?'))
                    .collect();
                item_data.push(text_bytes.len() as u8);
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

fn extract_rect_field(expr: &Expr, field_name: &str) -> Result<(i16, i16, i16, i16), String> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == field_name {
                    // Rect::new(t, l, b, r) call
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
    Err(format!("Could not extract '{}' rect field", field_name))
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

fn generate_dlog_rez(id: i16, expr: &Expr) -> Result<String, String> {
    let bounds = extract_rect_field(expr, "bounds")?;
    let title = extract_string_field(expr, "title")?;
    let proc_id = extract_int_field(expr, "proc_id")? as i16;
    let visible = extract_bool_field(expr, "visible").unwrap_or(true);
    let go_away = extract_bool_field(expr, "go_away").unwrap_or(false);
    let ditl_id = extract_int_field(expr, "ditl_id")? as i16;

    let mut output = format!("data 'DLOG' ({}) {{\n", id);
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
    let title_bytes: Vec<u8> = title
        .chars()
        .map(|c| char_to_macroman(c).unwrap_or(b'?'))
        .collect();
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(&title_bytes);

    for chunk in data.chunks(16) {
        output.push_str(&format!("    $\"{}\"\n", bytes_to_hex(chunk)));
    }

    output.push_str("};\n");
    Ok(output)
}

fn generate_alrt_rez(id: i16, expr: &Expr) -> Result<String, String> {
    let bounds = extract_rect_field(expr, "bounds")?;
    let ditl_id = extract_int_field(expr, "ditl_id")? as i16;

    let mut output = format!("data 'ALRT' ({}) {{\n", id);
    let mut data = Vec::new();

    // Bounds
    data.extend_from_slice(&bounds.0.to_be_bytes());
    data.extend_from_slice(&bounds.1.to_be_bytes());
    data.extend_from_slice(&bounds.2.to_be_bytes());
    data.extend_from_slice(&bounds.3.to_be_bytes());

    // DITL ID
    data.extend_from_slice(&ditl_id.to_be_bytes());

    // Stages (default: 0x5555 = all stages same, highlight default button)
    data.extend_from_slice(&0x5555u16.to_be_bytes());

    for chunk in data.chunks(16) {
        output.push_str(&format!("    $\"{}\"\n", bytes_to_hex(chunk)));
    }

    output.push_str("};\n");
    Ok(output)
}

fn generate_wind_rez(id: i16, expr: &Expr) -> Result<String, String> {
    let bounds = extract_rect_field(expr, "bounds")?;
    let title = extract_string_field(expr, "title")?;
    let proc_id = extract_window_proc(expr)?;
    let visible = extract_bool_field(expr, "visible").unwrap_or(true);
    let go_away = extract_bool_field(expr, "go_away").unwrap_or(true);

    let mut output = format!("data 'WIND' ({}) {{\n", id);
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
    let title_bytes: Vec<u8> = title
        .chars()
        .map(|c| char_to_macroman(c).unwrap_or(b'?'))
        .collect();
    data.push(title_bytes.len() as u8);
    data.extend_from_slice(&title_bytes);

    for chunk in data.chunks(16) {
        output.push_str(&format!("    $\"{}\"\n", bytes_to_hex(chunk)));
    }

    output.push_str("};\n");
    Ok(output)
}

fn extract_window_proc(expr: &Expr) -> Result<i16, String> {
    if let Expr::Struct(s) = expr {
        for field in &s.fields {
            if let syn::Member::Named(ident) = &field.member {
                if ident == "proc_id" {
                    // It's a WindowProc enum variant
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

fn generate_strn_rez(id: i16, expr: &Expr) -> Result<String, String> {
    let strings = extract_array_field(expr, "strings")?;

    let mut output = format!("data 'STR#' ({}) {{\n", id);
    let mut data = Vec::new();

    // String count
    data.extend_from_slice(&(strings.len() as i16).to_be_bytes());

    // Strings (Pascal strings)
    for string_expr in strings {
        if let Expr::Lit(lit) = string_expr {
            if let syn::Lit::Str(s) = &lit.lit {
                let text = s.value();
                let text_bytes: Vec<u8> = text
                    .chars()
                    .map(|c| char_to_macroman(c).unwrap_or(b'?'))
                    .collect();
                data.push(text_bytes.len() as u8);
                data.extend_from_slice(&text_bytes);
            }
        }
    }

    for chunk in data.chunks(16) {
        output.push_str(&format!("    $\"{}\"\n", bytes_to_hex(chunk)));
    }

    output.push_str("};\n");
    Ok(output)
}

fn generate_vers_rez(id: i16, expr: &Expr) -> Result<String, String> {
    let major = extract_int_field(expr, "major")? as u8;
    let minor = extract_int_field(expr, "minor")? as u8;
    let patch = extract_int_field(expr, "patch").unwrap_or(0) as u8;
    let stage = extract_release_stage(expr)?;
    let short_string = extract_string_field(expr, "short_string")?;
    let long_string = extract_string_field(expr, "long_string")?;

    let mut output = format!("data 'vers' ({}) {{\n", id);
    let mut data = Vec::new();

    // Major version (BCD)
    data.push(major);
    // Minor.patch (BCD: minor in high nibble, patch in low nibble)
    data.push((minor << 4) | (patch & 0x0F));
    // Stage
    data.push(stage);
    // Non-release version
    data.push(0);
    // Region (USA = 0)
    data.extend_from_slice(&0u16.to_be_bytes());

    // Short version string (Pascal)
    let short_bytes: Vec<u8> = short_string
        .chars()
        .map(|c| char_to_macroman(c).unwrap_or(b'?'))
        .collect();
    data.push(short_bytes.len() as u8);
    data.extend_from_slice(&short_bytes);

    // Long version string (Pascal)
    let long_bytes: Vec<u8> = long_string
        .chars()
        .map(|c| char_to_macroman(c).unwrap_or(b'?'))
        .collect();
    data.push(long_bytes.len() as u8);
    data.extend_from_slice(&long_bytes);

    for chunk in data.chunks(16) {
        output.push_str(&format!("    $\"{}\"\n", bytes_to_hex(chunk)));
    }

    output.push_str("};\n");
    Ok(output)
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

fn generate_icon_rez(id: i16, _expr: &Expr) -> Result<String, String> {
    // Icon resources are 128 bytes of bitmap data
    // For now, generate a placeholder
    let mut output = format!("data 'ICON' ({}) {{\n", id);
    output.push_str("    /* 32x32 1-bit icon */\n");
    for _ in 0..8 {
        output.push_str("    $\"0000 0000 0000 0000 0000 0000 0000 0000\"\n");
    }
    output.push_str("};\n");
    Ok(output)
}

fn generate_icn_mask_rez(id: i16, _expr: &Expr) -> Result<String, String> {
    // ICN# is 256 bytes: 128 for icon + 128 for mask
    let mut output = format!("data 'ICN#' ({}) {{\n", id);
    output.push_str("    /* Icon data (128 bytes) */\n");
    for _ in 0..8 {
        output.push_str("    $\"0000 0000 0000 0000 0000 0000 0000 0000\"\n");
    }
    output.push_str("    /* Mask data (128 bytes) */\n");
    for _ in 0..8 {
        output.push_str("    $\"0000 0000 0000 0000 0000 0000 0000 0000\"\n");
    }
    output.push_str("};\n");
    Ok(output)
}

fn generate_icl8_rez(id: i16, _expr: &Expr) -> Result<String, String> {
    // icl8 is 1024 bytes (32x32 8-bit)
    let mut output = format!("data 'icl8' ({}) {{\n", id);
    output.push_str("    /* 32x32 8-bit color icon */\n");
    for _ in 0..64 {
        output.push_str("    $\"0000 0000 0000 0000 0000 0000 0000 0000\"\n");
    }
    output.push_str("};\n");
    Ok(output)
}

fn generate_ics_rez(id: i16, _expr: &Expr) -> Result<String, String> {
    // ics# is 64 bytes: 32 for icon + 32 for mask
    let mut output = format!("data 'ics#' ({}) {{\n", id);
    output.push_str("    /* Small icon data (32 bytes) */\n");
    output.push_str("    $\"0000 0000 0000 0000 0000 0000 0000 0000\"\n");
    output.push_str("    $\"0000 0000 0000 0000 0000 0000 0000 0000\"\n");
    output.push_str("    /* Small mask data (32 bytes) */\n");
    output.push_str("    $\"0000 0000 0000 0000 0000 0000 0000 0000\"\n");
    output.push_str("    $\"0000 0000 0000 0000 0000 0000 0000 0000\"\n");
    output.push_str("};\n");
    Ok(output)
}
