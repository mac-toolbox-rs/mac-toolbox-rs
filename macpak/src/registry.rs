//! Registry file parser for reading resource data from build artifacts.
//!
//! The registry file format is:
//! ```text
//! # Comments start with #
//! TYPE|ID|NAME|BASE64_DATA
//! MENU|128|Apple Menu|AACAABREb2VzIHdvcms=
//! ```
//!
//! # PSTR Entries
//!
//! PSTR entries are special - they represent inline Pascal strings from the
//! `p_rsrc!` macro. They are collected, deduplicated by hash, and assembled
//! into two STR# resources:
//!
//! - STR# 32000: The actual strings (1-based indexed)
//! - STR# 32001: Hash lookup table (sorted array of (hash, index) pairs)
//!
//! Format: `PSTR|<hash16>||<base64_macroman_bytes>`

use base64::{engine::general_purpose::STANDARD, Engine};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

use crate::resource::{Resource, TypeCode};

/// Resource ID for the shared string list used by `p_rsrc!` macro.
pub const SHARED_STR_RSRC_ID: i16 = 32000;

/// Resource ID for the hash lookup table used by `p_rsrc!` macro.
pub const SHARED_STR_LOOKUP_ID: i16 = 32001;

/// Parse a registry file and return all resources.
pub fn parse_registry_file(path: &Path) -> io::Result<Vec<Resource>> {
    let contents = fs::read_to_string(path)?;
    Ok(parse_registry(&contents))
}

/// Parse registry contents and return all resources.
///
/// When duplicate resources exist (same type and ID), the **last** entry wins.
/// This ensures that incremental builds pick up the latest version of each resource.
pub fn parse_registry(contents: &str) -> Vec<Resource> {
    use std::collections::HashMap;

    // Use a map to deduplicate by (type_code, id), keeping the last entry
    let mut resource_map: HashMap<([u8; 4], i16), Resource> = HashMap::new();

    for line in contents.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        // Skip PSTR entries - they're handled separately by assemble_pstr_resources
        if line.starts_with("PSTR|") {
            continue;
        }
        if let Some(resource) = parse_registry_line(line) {
            // Insert or replace - last entry wins
            resource_map.insert((resource.type_code, resource.id), resource);
        }
    }

    resource_map.into_values().collect()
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

/// A PSTR entry from the registry (inline Pascal string from `p_rsrc!` macro).
#[derive(Debug, Clone)]
pub struct PstrEntry {
    /// The FNV-1a hash of the MacRoman string bytes
    pub hash: u16,
    /// The MacRoman-encoded string bytes (without length prefix)
    pub data: Vec<u8>,
}

/// Parse PSTR entries from registry contents.
///
/// PSTR entries have the format: `PSTR|<hash16>||<base64_macroman_bytes>`
/// The ID field contains the hash, and the name field is empty.
pub fn parse_pstr_entries(contents: &str) -> Vec<PstrEntry> {
    contents
        .lines()
        .filter(|line| line.starts_with("PSTR|"))
        .filter_map(|line| {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() != 4 {
                return None;
            }
            let hash: u16 = parts[1].parse().ok()?;
            let data = STANDARD.decode(parts[3]).ok()?;
            Some(PstrEntry { hash, data })
        })
        .collect()
}

/// Collect and deduplicate PSTR entries, then generate STR# resources.
///
/// Returns two resources:
/// - STR# 32000: The actual strings as a Pascal string list
/// - STR# 32001: The hash lookup table (binary blob)
///
/// If there are no PSTR entries, returns an empty vector.
pub fn assemble_pstr_resources(contents: &str) -> Vec<Resource> {
    let entries = parse_pstr_entries(contents);
    if entries.is_empty() {
        return Vec::new();
    }

    // Deduplicate by hash (keep first occurrence)
    let mut seen: HashMap<u16, Vec<u8>> = HashMap::new();
    for entry in entries {
        seen.entry(entry.hash).or_insert(entry.data);
    }

    // Sort by hash for binary search at runtime
    let mut sorted: Vec<(u16, Vec<u8>)> = seen.into_iter().collect();
    sorted.sort_by_key(|(hash, _)| *hash);

    // Build STR# 32000: String list resource
    // Format: count (2 bytes BE) + pascal strings (length byte + data)
    let mut str_data = Vec::new();
    let count = sorted.len() as i16;
    str_data.extend_from_slice(&count.to_be_bytes());

    for (_, string_bytes) in &sorted {
        let len = string_bytes.len().min(255) as u8;
        str_data.push(len);
        str_data.extend_from_slice(&string_bytes[..len as usize]);
    }

    // Build STR# 32001: Hash lookup table
    // Format: count (2 bytes BE) + one pascal string containing binary table
    // Table is: [(hash: u16 BE, index: u16 BE), ...]
    let mut lookup_data = Vec::new();
    lookup_data.extend_from_slice(&1i16.to_be_bytes()); // 1 string in the list

    // Build the binary table
    let mut table_bytes = Vec::new();
    for (i, (hash, _)) in sorted.iter().enumerate() {
        let index = (i + 1) as u16; // 1-based index
        table_bytes.extend_from_slice(&hash.to_be_bytes());
        table_bytes.extend_from_slice(&index.to_be_bytes());
    }

    // Encode as pascal string (can be up to 255 bytes)
    // For larger tables, we need a different approach
    if table_bytes.len() <= 255 {
        lookup_data.push(table_bytes.len() as u8);
        lookup_data.extend_from_slice(&table_bytes);
    } else {
        // For tables larger than 255 bytes, split into multiple strings
        // Each string holds up to 252 bytes (63 entries * 4 bytes)
        let chunks: Vec<&[u8]> = table_bytes.chunks(252).collect();
        lookup_data.clear();
        lookup_data.extend_from_slice(&(chunks.len() as i16).to_be_bytes());
        for chunk in chunks {
            lookup_data.push(chunk.len() as u8);
            lookup_data.extend_from_slice(chunk);
        }
    }

    vec![
        Resource::new(*b"STR#", SHARED_STR_RSRC_ID, str_data),
        Resource::new(*b"STR#", SHARED_STR_LOOKUP_ID, lookup_data),
    ]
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

    #[test]
    fn test_parse_pstr_entries() {
        // "Hello" encoded as base64
        let contents = r#"
# Resource registry
MENU|128|Apple|AQIDBA==
PSTR|12345||SGVsbG8=
PSTR|54321||V29ybGQ=
"#;
        let entries = parse_pstr_entries(contents);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].hash, 12345);
        assert_eq!(entries[0].data, b"Hello");
        assert_eq!(entries[1].hash, 54321);
        assert_eq!(entries[1].data, b"World");
    }

    #[test]
    fn test_assemble_pstr_resources_empty() {
        let contents = r#"
MENU|128|Apple|AQIDBA==
"#;
        let resources = assemble_pstr_resources(contents);
        assert!(resources.is_empty());
    }

    #[test]
    fn test_assemble_pstr_resources() {
        // Two strings with different hashes
        let contents = r#"
PSTR|100||SGVsbG8=
PSTR|200||V29ybGQ=
"#;
        let resources = assemble_pstr_resources(contents);
        assert_eq!(resources.len(), 2);

        // First resource is STR# 32000 (strings)
        assert_eq!(resources[0].type_code, *b"STR#");
        assert_eq!(resources[0].id, SHARED_STR_RSRC_ID);

        // Check STR# format: count (2 bytes) + strings
        let str_data = &resources[0].data;
        let count = i16::from_be_bytes([str_data[0], str_data[1]]);
        assert_eq!(count, 2); // Two strings

        // Second resource is STR# 32001 (lookup table)
        assert_eq!(resources[1].type_code, *b"STR#");
        assert_eq!(resources[1].id, SHARED_STR_LOOKUP_ID);
    }

    #[test]
    fn test_assemble_pstr_deduplication() {
        // Same hash appears twice - should deduplicate to 2 unique strings
        let contents = r#"
PSTR|12345||SGVsbG8=
PSTR|12345||SGVsbG8=
PSTR|54321||V29ybGQ=
"#;
        let resources = assemble_pstr_resources(contents);
        assert_eq!(resources.len(), 2);

        // Check that we only have 2 strings (one deduplicated, one unique)
        let str_data = &resources[0].data;
        let count = i16::from_be_bytes([str_data[0], str_data[1]]);
        assert_eq!(count, 2);
    }

    #[test]
    fn test_parse_registry_deduplication() {
        // Same type and ID appears twice - last entry should win
        let contents = r#"
MENU|128|OldMenu|AQIDBA==
MENU|129|File|BQYHCA==
MENU|128|NewMenu|CQoLDA==
"#;
        let resources = parse_registry(contents);
        // Should only have 2 resources (MENU 128 and MENU 129)
        assert_eq!(resources.len(), 2);

        // Find MENU 128 and verify it has the newer data
        let menu_128 = resources.iter().find(|r| r.id == 128).unwrap();
        assert_eq!(menu_128.name, Some("NewMenu".to_string()));
        assert_eq!(menu_128.data, vec![9, 10, 11, 12]); // CQoLDA== decoded
    }
}
