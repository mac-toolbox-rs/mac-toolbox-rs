//! cargo-macpak - Cargo subcommand for building Mac OS 9 applications.
//!
//! Usage:
//!   cargo macpak build [cargo build options]
//!
//! This wraps `cargo build` and automatically:
//! 1. Sets the target to powerpc-unknown-macos9
//! 2. Parses build output to find compiled binaries
//! 3. Applies resource forks to each binary

use macpak::{registry, system_resources, writer, ResourceFork};
use serde::Deserialize;
use std::env;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    // cargo calls us as "cargo-macpak macpak <args>"
    // Skip program name and "macpak" if present
    let args: Vec<&str> = args
        .iter()
        .skip(1)
        .skip_while(|a| *a == "macpak")
        .map(|s| s.as_str())
        .collect();

    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_usage();
        return Ok(());
    }

    match args[0] {
        "build" => run_build(&args[1..])?,
        cmd => {
            eprintln!("Unknown subcommand: {}", cmd);
            eprintln!("Run 'cargo macpak --help' for usage");
            std::process::exit(1);
        }
    }

    Ok(())
}

fn print_usage() {
    eprintln!("cargo-macpak - Build Mac OS 9 applications");
    eprintln!();
    eprintln!("Usage: cargo macpak build [cargo build options]");
    eprintln!();
    eprintln!("This command wraps 'cargo build' and automatically:");
    eprintln!("  - Sets target to powerpc-unknown-macos9");
    eprintln!("  - Applies resource forks to compiled binaries");
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  cargo macpak build --example menu_bar");
    eprintln!("  cargo macpak build --release");
    eprintln!("  cargo macpak build -p my-app");
}

fn run_build(args: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cargo_args = vec!["build"];
    cargo_args.extend(args);

    // Add target if not specified
    if !args.iter().any(|a| a.starts_with("--target") || *a == "-target") {
        cargo_args.push("--target");
        cargo_args.push("powerpc-unknown-macos9");
    }

    // Add message format for JSON output
    cargo_args.push("--message-format=json");

    println!("Running: cargo {}", cargo_args.join(" "));

    let mut child = Command::new("cargo")
        .args(&cargo_args)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;

    let stdout = child.stdout.take().expect("Failed to capture stdout");
    let reader = BufReader::new(stdout);

    let mut binaries = Vec::new();
    let mut target_dir: Option<PathBuf> = None;

    for line in reader.lines() {
        let line = line?;

        // Try to parse as cargo JSON message
        if let Ok(msg) = serde_json::from_str::<CargoMessage>(&line) {
            match msg {
                CargoMessage::CompilerArtifact(artifact) => {
                    // Look for executable artifacts
                    if artifact.target.kind.iter().any(|k| k == "bin" || k == "example") {
                        if let Some(exe) = artifact.executable {
                            binaries.push(PathBuf::from(exe));
                        }
                    }

                    // Track target directory
                    if target_dir.is_none() {
                        if let Some(first_file) = artifact.filenames.first() {
                            let path = PathBuf::from(first_file);
                            target_dir = path.ancestors()
                                .find(|p| p.file_name().map(|n| n == "target").unwrap_or(false))
                                .map(|p| p.to_path_buf());
                        }
                    }
                }
                CargoMessage::BuildFinished(finished) => {
                    if !finished.success {
                        return Err("Build failed".into());
                    }
                }
                _ => {}
            }
        }
    }

    let status = child.wait()?;
    if !status.success() {
        return Err("Build failed".into());
    }

    if binaries.is_empty() {
        println!("No executables found to package");
        return Ok(());
    }

    // Find registry file
    let registry_path = target_dir
        .as_ref()
        .map(|d| d.join("resources/mac-toolbox.registry"))
        .filter(|p| p.exists());

    // Package each binary
    for binary in &binaries {
        package_binary(binary, registry_path.as_deref())?;
    }

    println!();
    println!("Packaged {} binary(ies)", binaries.len());

    Ok(())
}

fn package_binary(
    binary_path: &Path,
    registry_path: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let fragment_name = binary_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Application");

    println!();
    println!("Packaging: {}", binary_path.display());

    let mut fork = ResourceFork::new();

    // Add system resources
    fork.add(system_resources::generate_cfrg(fragment_name));
    fork.add(system_resources::generate_size());
    fork.add(system_resources::generate_default_vers());

    // Load resources from registry if available
    if let Some(registry) = registry_path {
        let resources = registry::parse_registry_file(registry)?;
        if !resources.is_empty() {
            println!("  Loaded {} resources from registry", resources.len());
            fork.add_all(resources);
        }
    }

    // Build and apply
    let data = fork.build()?;
    println!("  Resource fork: {} bytes", data.len());

    writer::apply_resources(binary_path, &data)?;
    println!("  Applied resources and Finder info");

    Ok(())
}

// Cargo JSON message types

#[derive(Debug, Deserialize)]
#[serde(tag = "reason")]
#[serde(rename_all = "kebab-case")]
enum CargoMessage {
    CompilerArtifact(CompilerArtifact),
    BuildFinished(BuildFinished),
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
struct CompilerArtifact {
    target: Target,
    filenames: Vec<String>,
    executable: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Target {
    kind: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct BuildFinished {
    success: bool,
}
