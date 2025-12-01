//! macpak CLI - Package Mac OS 9 applications with resource forks.
//!
//! Usage:
//!   macpak <binary> [--name <fragment_name>] [--registry <path>]
//!
//! This tool:
//! 1. Generates cfrg, SIZE, and vers system resources
//! 2. Reads additional resources from the registry file
//! 3. Builds the resource fork binary
//! 4. Writes to the binary's resource fork (macOS extended attribute)
//! 5. Sets Finder info to mark as application

use macpak::{registry, system_resources, writer, ResourceFork};
use std::env;
use std::path::{Path, PathBuf};
use std::process;

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        print_usage(&args[0]);
        return Ok(());
    }

    let binary_path = PathBuf::from(&args[1]);

    // Parse optional arguments
    let mut fragment_name: Option<String> = None;
    let mut registry_path: Option<PathBuf> = None;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--name" | "-n" => {
                i += 1;
                if i < args.len() {
                    fragment_name = Some(args[i].clone());
                }
            }
            "--registry" | "-r" => {
                i += 1;
                if i < args.len() {
                    registry_path = Some(PathBuf::from(&args[i]));
                }
            }
            _ => {
                eprintln!("Unknown argument: {}", args[i]);
                process::exit(1);
            }
        }
        i += 1;
    }

    // Default fragment name to binary filename without extension
    let fragment_name = fragment_name.unwrap_or_else(|| {
        binary_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Application")
            .to_string()
    });

    // Auto-detect registry path if not specified
    let registry_path = registry_path.or_else(|| find_registry(&binary_path));

    package_binary(&binary_path, &fragment_name, registry_path.as_deref())?;

    Ok(())
}

fn print_usage(program: &str) {
    eprintln!("macpak - Mac OS 9 Application Packaging Tool");
    eprintln!();
    eprintln!("Usage: {} <binary> [options]", program);
    eprintln!();
    eprintln!("Options:");
    eprintln!("  --name, -n <name>      Fragment name (default: binary filename)");
    eprintln!("  --registry, -r <path>  Path to resource registry file");
    eprintln!("  --help, -h             Show this help");
    eprintln!();
    eprintln!("Example:");
    eprintln!("  {} target/powerpc-unknown-macos9/release/myapp", program);
}

fn find_registry(binary_path: &Path) -> Option<PathBuf> {
    // Look for registry file relative to the binary
    // Common locations:
    // 1. target/resources/mac-toolbox.registry
    // 2. ../../../resources/mac-toolbox.registry (relative to binary in target/...)

    let target_dir = binary_path.ancestors().find(|p| {
        p.file_name()
            .map(|n| n == "target")
            .unwrap_or(false)
    })?;

    let registry = target_dir.join("resources/mac-toolbox.registry");
    if registry.exists() {
        return Some(registry);
    }

    None
}

fn package_binary(
    binary_path: &Path,
    fragment_name: &str,
    registry_path: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("Packaging: {}", binary_path.display());
    println!("  Fragment name: {}", fragment_name);

    let mut fork = ResourceFork::new();

    // Add system resources
    fork.add(system_resources::generate_cfrg(fragment_name));
    fork.add(system_resources::generate_size());
    fork.add(system_resources::generate_default_vers());

    // Load resources from registry if available
    if let Some(registry) = registry_path {
        println!("  Registry: {}", registry.display());
        let resources = registry::parse_registry_file(registry)?;
        println!("  Loaded {} resources from registry", resources.len());
        fork.add_all(resources);
    }

    // Build the resource fork
    let data = fork.build()?;
    println!("  Resource fork size: {} bytes", data.len());

    // Write to binary
    writer::apply_resources(binary_path, &data)?;
    println!("  Applied resource fork and Finder info");

    println!("Done!");
    Ok(())
}
