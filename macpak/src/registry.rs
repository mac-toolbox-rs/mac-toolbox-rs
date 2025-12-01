//! Registry file parser for reading resource data from build artifacts.
//!
//! The registry file format is:
//! ```text
//! # Comments start with #
//! TYPE|ID|NAME|BASE64_DATA
//! MENU|128|Apple Menu|AACAABREb2VzIHdvcms=
//! ```

use base64::{engine::general_purpose::STANDARD, Engine};
use std::fs;
use std::io;
use std::path::Path;

use crate::resource::{Resource, TypeCode};

/// Parse a registry file and return all resources.
pub fn parse_registry_file(path: &Path) -> io::Result<Vec<Resource>> {
    let contents = fs::read_to_string(path)?;
    Ok(parse_registry(&contents))
}

/// Parse registry contents and return all resources.
pub fn parse_registry(contents: &str) -> Vec<Resource> {
    contents
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .filter_map(parse_registry_line)
        .collect()
}

/// Parse a single registry line.
fn parse_registry_line(line: &str) -> Option<Resource> {
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() != 4 {
        return None;
    }

    let type_code: TypeCode = parts[0].as_bytes().try_into().ok()?;
    let id: i16 = parts[1].parse().ok()?;
    let name = parts[2];
    let data = STANDARD.decode(parts[3]).ok()?;

    let resource = if name.is_empty() {
        Resource::new(type_code, id, data)
    } else {
        Resource::with_name(type_code, id, name, data)
    };

    Some(resource)
}

/// Encode a resource as a registry line.
pub fn encode_registry_line(resource: &Resource) -> String {
    let type_str = std::str::from_utf8(&resource.type_code).unwrap_or("????");
    let name = resource.name.as_deref().unwrap_or("");
    let data = STANDARD.encode(&resource.data);
    format!("{}|{}|{}|{}", type_str, resource.id, name, data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::types;

    #[test]
    fn test_parse_registry_line() {
        let line = "MENU|128|Apple Menu|AQIDBA==";
        let resource = parse_registry_line(line).unwrap();
        assert_eq!(resource.type_code, types::MENU);
        assert_eq!(resource.id, 128);
        assert_eq!(resource.name, Some("Apple Menu".to_string()));
        assert_eq!(resource.data, vec![1, 2, 3, 4]);
    }

    #[test]
    fn test_parse_registry_line_no_name() {
        let line = "cfrg|0||AQIDBA==";
        let resource = parse_registry_line(line).unwrap();
        assert_eq!(resource.type_code, types::CFRG);
        assert_eq!(resource.id, 0);
        assert_eq!(resource.name, None);
    }

    #[test]
    fn test_parse_registry() {
        let contents = r#"
# Resource registry
MENU|128|Apple|AQIDBA==
MENU|129|File|BQYHCA==
"#;
        let resources = parse_registry(contents);
        assert_eq!(resources.len(), 2);
    }

    #[test]
    fn test_encode_registry_line() {
        let resource = Resource::with_name(types::MENU, 128, "Test", vec![1, 2, 3, 4]);
        let line = encode_registry_line(&resource);
        assert_eq!(line, "MENU|128|Test|AQIDBA==");
    }

    #[test]
    fn test_roundtrip() {
        let original = Resource::with_name(types::MENU, 128, "Test Menu", vec![1, 2, 3, 4, 5]);
        let encoded = encode_registry_line(&original);
        let parsed = parse_registry_line(&encoded).unwrap();

        assert_eq!(original.type_code, parsed.type_code);
        assert_eq!(original.id, parsed.id);
        assert_eq!(original.name, parsed.name);
        assert_eq!(original.data, parsed.data);
    }
}
