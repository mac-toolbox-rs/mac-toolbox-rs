//! Resource registry for collecting resources across compilation.
//!
//! This module handles writing resource definitions to a registry file
//! that the justfile can read to generate the final .r file.
//!
//! The registry uses `CARGO_MANIFEST_DIR` which is available to proc macros,
//! and writes to `target/resources/{crate_name}.registry` relative to the
//! workspace root.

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

        // Get crate name from manifest dir (last component)
        let crate_name = PathBuf::from(&manifest_dir)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        return Some(resources_dir.join(format!("{}.registry", crate_name)));
    }

    // Fallback: try OUT_DIR (available in build scripts)
    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        return Some(PathBuf::from(out_dir).join("resources.registry"));
    }

    None
}

/// Register a resource in the registry file.
///
/// This appends an entry to the registry file with the resource type,
/// ID, name, and Rez output.
pub fn register_resource(
    res_type: &str,
    id: i16,
    name: String,
    rez_output: &str,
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

    // Escape newlines in Rez output for single-line storage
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

/// Clear the registry file.
///
/// Called at the start of a build to remove stale entries.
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
