//! Resource registry for collecting resources across compilation.
//!
//! This module handles writing resource definitions to a registry file
//! that macpak can read to generate resource forks.
//!
//! The registry uses `CARGO_MANIFEST_DIR` which is available to proc macros,
//! and writes to `target/resources/mac-toolbox.registry` relative to the
//! workspace root.
//!
//! ## Registry Format
//!
//! Each line contains: `TYPE|ID|NAME|BASE64_DATA`
//! - TYPE: 4-character resource type code (e.g., "MENU")
//! - ID: Resource ID as decimal integer
//! - NAME: Resource name (can be empty)
//! - BASE64_DATA: Binary resource data encoded as base64

use base64::{engine::general_purpose::STANDARD, Engine};
use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

/// Get the registry file path.
///
/// Uses CARGO_MANIFEST_DIR to find the workspace root, then writes to
/// `target/resources/` directory.
fn registry_path() -> Option<PathBuf> {
    // CARGO_MANIFEST_DIR is available to proc macros - it's the directory
    // containing the Cargo.toml of the crate being compiled
    if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
        // Walk up to find workspace root (where the top-level Cargo.toml is)
        let mut path = PathBuf::from(&manifest_dir);

        // Try to find workspace root by looking for a Cargo.toml with [workspace]
        // For simplicity, we'll just go up one level if we're in a workspace member
        loop {
            let cargo_toml = path.join("Cargo.toml");
            if cargo_toml.exists() {
                if let Ok(content) = std::fs::read_to_string(&cargo_toml) {
                    if content.contains("[workspace]") {
                        // Found workspace root
                        break;
                    }
                }
            }
            if !path.pop() {
                // Couldn't find workspace root, use manifest dir
                path = PathBuf::from(&manifest_dir);
                break;
            }
        }

        // Create target/resources directory
        let resources_dir = path.join("target").join("resources");
        let _ = create_dir_all(&resources_dir);

        // Use a single registry file for the workspace
        return Some(resources_dir.join("mac-toolbox.registry"));
    }

    // Fallback: try OUT_DIR (available in build scripts)
    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        return Some(PathBuf::from(out_dir).join("resources.registry"));
    }

    None
}

/// Register a resource in the registry file with binary data.
///
/// This appends an entry to the registry file with the resource type,
/// ID, name, and base64-encoded binary data.
pub fn register_resource_binary(
    res_type: &str,
    id: i16,
    name: &str,
    data: &[u8],
) -> Result<(), String> {
    let path = match registry_path() {
        Some(p) => p,
        None => {
            // Not in a build context, skip registration
            return Ok(());
        }
    };

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        let _ = create_dir_all(parent);
    }

    // Encode binary data as base64
    let base64_data = STANDARD.encode(data);

    let entry = format!("{}|{}|{}|{}\n", res_type, id, name, base64_data);

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("Failed to open registry file: {}", e))?;

    file.write_all(entry.as_bytes())
        .map_err(|e| format!("Failed to write to registry: {}", e))?;

    Ok(())
}

/// Register a resource in the registry file (legacy Rez format).
///
/// This is kept for backward compatibility during the transition.
/// New code should use `register_resource_binary` instead.
#[allow(dead_code)]
pub fn register_resource(
    res_type: &str,
    id: i16,
    name: String,
    rez_output: &str,
) -> Result<(), String> {
    let path = match registry_path() {
        Some(p) => p,
        None => {
            return Ok(());
        }
    };

    if let Some(parent) = path.parent() {
        let _ = create_dir_all(parent);
    }

    let escaped_rez = rez_output.replace('\\', "\\\\").replace('\n', "\\n");
    let entry = format!("{}|{}|{}|{}\n", res_type, id, name, escaped_rez);

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("Failed to open registry file: {}", e))?;

    file.write_all(entry.as_bytes())
        .map_err(|e| format!("Failed to write to registry: {}", e))?;

    Ok(())
}

/// Read all resources from the registry file.
///
/// Returns a vector of (type, id, name, rez_output) tuples.
#[allow(dead_code)]
pub fn read_registry() -> Result<Vec<(String, i16, String, String)>, String> {
    let path = match registry_path() {
        Some(p) => p,
        None => return Ok(Vec::new()),
    };

    if !path.exists() {
        return Ok(Vec::new());
    }

    let content =
        std::fs::read_to_string(&path).map_err(|e| format!("Failed to read registry: {}", e))?;

    let mut resources = Vec::new();

    for line in content.lines() {
        let parts: Vec<&str> = line.splitn(4, '|').collect();
        if parts.len() == 4 {
            let res_type = parts[0].to_string();
            let id: i16 = parts[1].parse().unwrap_or(0);
            let name = parts[2].to_string();
            let rez_output = parts[3].replace("\\n", "\n").replace("\\\\", "\\");
            resources.push((res_type, id, name, rez_output));
        }
    }

    Ok(resources)
}

/// Look up a resource ID by const name from the registry.
///
/// This is used when a DLOG/ALRT references a DITL by const name
/// (e.g., `ditl: ABOUT_ITEMS`) instead of a literal ID.
pub fn lookup_resource_by_name(const_name: &str) -> Option<i16> {
    let path = registry_path()?;

    if !path.exists() {
        return None;
    }

    let content = std::fs::read_to_string(&path).ok()?;

    for line in content.lines() {
        let parts: Vec<&str> = line.splitn(4, '|').collect();
        if parts.len() >= 3 && parts[2] == const_name {
            return parts[1].parse().ok();
        }
    }

    None
}

/// Clear the registry file.
///
/// Called at the start of a build to remove stale entries.
#[allow(dead_code)]
pub fn clear_registry() -> Result<(), String> {
    let path = match registry_path() {
        Some(p) => p,
        None => return Ok(()),
    };

    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Failed to clear registry: {}", e))?;
    }

    Ok(())
}

/// Generate the complete .r file from the registry.
///
/// This is called by build.rs after compilation to collect all
/// registered resources into a single Rez source file.
#[allow(dead_code)]
pub fn generate_rez_file() -> Result<String, String> {
    let resources = read_registry()?;

    if resources.is_empty() {
        return Ok(String::new());
    }

    let mut output = String::new();
    output.push_str("/* Generated by mac-toolbox-rsrc - DO NOT EDIT */\n\n");

    for (_res_type, _id, _name, rez_output) in resources {
        output.push_str(&rez_output);
        output.push('\n');
    }

    Ok(output)
}
