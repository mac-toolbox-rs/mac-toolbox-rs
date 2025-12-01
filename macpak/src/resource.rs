//! Resource types and data structures for Classic Mac OS resource forks.

/// A four-character type code (e.g., 'MENU', 'cfrg', 'SIZE').
pub type TypeCode = [u8; 4];

/// A single resource entry.
#[derive(Debug, Clone)]
pub struct Resource {
    /// Four-character type code (e.g., b"MENU", b"cfrg").
    pub type_code: TypeCode,
    /// Resource ID (can be negative, e.g., SIZE uses -1).
    pub id: i16,
    /// Optional resource name.
    pub name: Option<String>,
    /// Resource attributes (typically 0).
    pub attributes: u8,
    /// The raw resource data.
    pub data: Vec<u8>,
}

impl Resource {
    /// Create a new resource with the given type, ID, and data.
    pub fn new(type_code: TypeCode, id: i16, data: Vec<u8>) -> Self {
        Self {
            type_code,
            id,
            name: None,
            attributes: 0,
            data,
        }
    }

    /// Create a new resource with a name.
    pub fn with_name(type_code: TypeCode, id: i16, name: impl Into<String>, data: Vec<u8>) -> Self {
        Self {
            type_code,
            id,
            name: Some(name.into()),
            attributes: 0,
            data,
        }
    }

    /// Set resource attributes.
    pub fn with_attributes(mut self, attributes: u8) -> Self {
        self.attributes = attributes;
        self
    }
}

/// Common resource type codes.
pub mod types {
    use super::TypeCode;

    pub const MENU: TypeCode = *b"MENU";
    pub const CFRG: TypeCode = *b"cfrg";
    pub const SIZE: TypeCode = *b"SIZE";
    pub const VERS: TypeCode = *b"vers";
    pub const DLOG: TypeCode = *b"DLOG";
    pub const DITL: TypeCode = *b"DITL";
    pub const WIND: TypeCode = *b"WIND";
    pub const ICON: TypeCode = *b"ICON";
    pub const SICN: TypeCode = *b"sicn";
    pub const CICN: TypeCode = *b"cicn";
    pub const PICT: TypeCode = *b"PICT";
    pub const STR: TypeCode = *b"STR ";
    pub const STRL: TypeCode = *b"STR#";
}
