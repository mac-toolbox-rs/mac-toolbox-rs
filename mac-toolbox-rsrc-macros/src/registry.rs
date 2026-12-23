//! How a resource gets from a macro to the application's resource fork.
//!
//! A resource travels with the code of the crate that defines it. Each macro
//! adds to its output a static that holds the resource, in the object file
//! section `.mac_rsrc`:
//!
//! ```text
//! offset  size
//!      0     8   "MacRsrc" and the format's version, 2
//!      8     4   the resource type
//!     12     2   the resource ID (big-endian, signed)
//!     14     1   the resource's attributes (purgeable 0x20, ...)
//!     15     1   the length of the name, n
//!     16     4   the length of the data (big-endian)
//!     20     n   the name (MacRoman)
//!   20+n         the data
//! ```
//!
//! Nothing in the program refers to these statics, so the linkers leave them
//! out of the program's code and data. The link step (`tools/mac_link.py`)
//! reads them from the object files it is given, which are the program and
//! the crates it depends on, and writes them to the resource fork.
//!
//! So an application gets the resources of exactly the code it is made of,
//! compiled with that code's features and for that CPU. There is no file on
//! the side that could be out of date or shared between programs.
//!
//! A resource can hold the ID of another resource that is named by its Rust
//! constant (`ditl: ABOUT_ITEMS`). The macro cannot know that constant's
//! value, so the static is made by a constant expression that writes the ID
//! into the bytes when rustc evaluates it ([`Patch`]). The constant may be
//! anywhere, another crate included.

use proc_macro2::{Literal, TokenStream};
use quote::quote;
use std::sync::Mutex;
use syn::parse::ParseStream;
use syn::{Ident, LitBool, LitStr};

/// The object file section the resources are in.
pub const SECTION: &str = ".mac_rsrc";

/// What every resource record starts with: a name and the format's version.
pub const MAGIC: &[u8; 8] = b"MacRsrc\x02";

/// The length of a record before the name and the data.
const HEADER: usize = 20;

/// What a resource has besides its type, ID and data. Every macro takes
/// these in its attribute: `name = "..."`, and `purgeable = true` and the
/// other attributes.
#[derive(Clone, Debug, Default)]
pub struct ResMeta {
    pub name: Option<String>,
    /// The Resource Manager's attribute bits.
    pub attrs: u8,
}

/// The resource attributes a macro can set, with their bits.
const ATTRIBUTES: &[(&str, u8)] = &[
    ("sys_heap", 0x40),
    ("purgeable", 0x20),
    ("locked", 0x10),
    ("protected", 0x08),
    ("preload", 0x04),
];

impl ResMeta {
    /// Read the value of `key = value` if the key is one of ours (the caller
    /// has read the key and the `=`). False means it is not: nothing was read.
    pub fn parse_value(&mut self, key: &Ident, input: ParseStream) -> syn::Result<bool> {
        let key_text = key.to_string();
        if key_text == "name" {
            let lit: LitStr = input.parse()?;
            let name = lit.value();
            match crate::macroman::encode(&name) {
                Ok(bytes) if bytes.len() <= 255 => {}
                Ok(_) => return Err(syn::Error::new_spanned(lit, "a resource name holds 255 characters at most")),
                Err(e) => return Err(syn::Error::new_spanned(lit, e)),
            }
            self.name = Some(name);
            return Ok(true);
        }
        if let Some(&(_, bit)) = ATTRIBUTES.iter().find(|(name, _)| *name == key_text) {
            let lit: LitBool = input.parse()?;
            if lit.value {
                self.attrs |= bit;
            } else {
                self.attrs &= !bit;
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// For error messages: the keys `parse_value` takes.
    pub const KEYS: &'static str = "name, purgeable, preload, locked, protected, sys_heap";
}

/// A value to write into a resource's data when rustc evaluates the static.
#[derive(Clone, Debug)]
pub struct Patch {
    /// Where in the data the bytes go.
    pub offset: usize,
    /// A constant expression, as source text: of type `i16`, or of type
    /// `&[u8; n]` when `bytes` is `n`.
    pub expr: String,
    /// 0 for an ID (two bytes), and otherwise the number of bytes that `expr`
    /// has to give (`include_bytes!("icon.icl8")`).
    pub bytes: usize,
}

impl Patch {
    /// The ID of the resource that the constant `path` names, which has to
    /// be of the type `marker` (`DialogItems`).
    pub fn resource_id(offset: usize, path: &str, marker: &str) -> Self {
        Patch {
            offset,
            expr: format!(
                "::mac_toolbox_rsrc::ResourceId::<::mac_toolbox_rsrc::id::{}>::get({})",
                marker, path
            ),
            bytes: 0,
        }
    }

    /// How many bytes it writes.
    fn len(&self) -> usize {
        if self.bytes == 0 { 2 } else { self.bytes }
    }
}

struct Pending {
    record: Vec<u8>,
    /// Offsets are into the record.
    patches: Vec<Patch>,
}

/// Records the current macro has made and not yet put in its output.
static PENDING: Mutex<Vec<Pending>> = Mutex::new(Vec::new());

/// Define a resource. The macro's entry point puts it in the output with
/// [`take_embedded`].
pub fn define(
    res_type: &str,
    id: i16,
    meta: &ResMeta,
    data: &[u8],
    patches: Vec<Patch>,
) -> Result<(), String> {
    let record = record(res_type, id, meta, data)?;
    let name_len = meta.name.as_ref().map_or(0, |n| n.chars().count());
    for patch in &patches {
        if patch.offset + patch.len() > data.len() {
            return Err("internal error: a value is placed outside the resource".to_string());
        }
    }
    let patches = patches
        .into_iter()
        .map(|p| Patch { offset: HEADER + name_len + p.offset, ..p })
        .collect();
    PENDING.lock().unwrap().push(Pending { record, patches });
    Ok(())
}

/// The bytes of a resource record.
pub fn record(res_type: &str, id: i16, meta: &ResMeta, data: &[u8]) -> Result<Vec<u8>, String> {
    let code = crate::macroman::encode(res_type)?;
    if code.len() != 4 {
        return Err(format!("resource type {:?} is not 4 characters", res_type));
    }
    let name = match &meta.name {
        Some(name) => crate::macroman::encode(name)?,
        None => Vec::new(),
    };
    if name.len() > 255 {
        return Err("a resource name holds 255 characters at most".to_string());
    }
    // The resource map keeps the data's place in 24 bits.
    if data.len() >= 1 << 24 {
        return Err("resource too large".to_string());
    }
    let mut bytes = Vec::with_capacity(HEADER + name.len() + data.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&code);
    bytes.extend_from_slice(&id.to_be_bytes());
    bytes.push(meta.attrs);
    bytes.push(name.len() as u8);
    bytes.extend_from_slice(&(data.len() as u32).to_be_bytes());
    bytes.extend_from_slice(&name);
    bytes.extend_from_slice(data);
    Ok(bytes)
}

/// The statics for the resources defined since the last call. Every macro
/// entry point adds this to its output (and calls it when it fails, so that
/// nothing is left for the next macro).
pub fn take_embedded() -> TokenStream {
    let pending: Vec<Pending> = std::mem::take(&mut *PENDING.lock().unwrap());
    let mut out = TokenStream::new();
    for Pending { record, patches } in pending {
        let len = Literal::usize_unsuffixed(record.len());
        let lit = Literal::byte_string(&record);
        let mut writes = TokenStream::new();
        for patch in patches {
            let expr: TokenStream = match patch.expr.parse() {
                Ok(tokens) => tokens,
                Err(e) => {
                    let message = format!("cannot read `{}`: {}", patch.expr, e);
                    out.extend(quote!(compile_error!(#message);));
                    continue;
                }
            };
            if patch.bytes > 0 {
                let (start, count) = (Literal::usize_unsuffixed(patch.offset), Literal::usize_unsuffixed(patch.bytes));
                writes.extend(quote! {
                    let part: &[u8; #count] = #expr;
                    let mut n = 0;
                    while n < #count {
                        bytes[#start + n] = part[n];
                        n += 1;
                    }
                });
                continue;
            }
            let high = Literal::usize_unsuffixed(patch.offset);
            let low = Literal::usize_unsuffixed(patch.offset + 1);
            writes.extend(quote! {
                let id: i16 = #expr;
                bytes[#high] = (id >> 8) as u8;
                bytes[#low] = id as u8;
            });
        }
        // The bytes are a constant for every target, so that a name which
        // does not exist is an error in a host build too. The static is only
        // for the Mac targets: other object formats have other rules for
        // section names.
        out.extend(quote! {
            const _: () = {
                const BYTES: [u8; #len] = {
                    #[allow(unused_mut)]
                    let mut bytes = *#lit;
                    #writes
                    bytes
                };
                #[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
                #[used]
                #[link_section = #SECTION]
                static MAC_RESOURCE: [u8; #len] = BYTES;
                #[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
                const _: [u8; #len] = BYTES;
            };
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_layout() {
        let meta = ResMeta { name: Some("Ab".to_string()), attrs: 0x20 };
        let bytes = record("MENU", -2, &meta, &[1, 2, 3]).unwrap();
        assert_eq!(&bytes[..8], b"MacRsrc\x02");
        assert_eq!(&bytes[8..12], b"MENU");
        assert_eq!(&bytes[12..14], &[0xFF, 0xFE]);
        assert_eq!(&bytes[14..16], &[0x20, 2]);
        assert_eq!(&bytes[16..20], &[0, 0, 0, 3]);
        assert_eq!(&bytes[20..22], b"Ab");
        assert_eq!(&bytes[22..], &[1, 2, 3]);
        assert!(record("TOOLONG", 1, &ResMeta::default(), &[]).is_err());
    }

    #[test]
    fn pending_and_patches() {
        let meta = ResMeta { name: Some("N".to_string()), attrs: 0 };
        let patch = Patch::resource_id(2, "ABOUT_ITEMS", "DialogItems");
        define("DLOG", 300, &meta, &[0, 0, 0, 0], vec![patch]).unwrap();
        assert!(define("DLOG", 301, &meta, &[0], vec![Patch { offset: 0, expr: "1".into(), bytes: 0 }]).is_err());
        let tokens = take_embedded().to_string();
        assert!(tokens.contains("link_section"));
        // 20 for the header, 1 for the name, 2 into the data
        assert!(tokens.contains("bytes [23]"), "{}", tokens);
        assert!(tokens.contains("bytes [24]"));
        assert!(tokens.contains("DialogItems"));
        assert!(take_embedded().is_empty());
    }
}
