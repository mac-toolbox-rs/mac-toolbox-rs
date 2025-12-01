//! macpak - Mac OS 9 Application Packaging Tool
//!
//! This crate provides tools for generating and writing Classic Mac OS
//! resource forks for PowerPC (PEF) applications.
//!
//! # Features
//!
//! - Generate resource fork binary data without external tools
//! - Support for system resources (cfrg, SIZE, vers)
//! - Parse binary registry files from proc macro output
//! - Write to macOS extended attributes
//!
//! # Example
//!
//! ```no_run
//! use macpak::{ResourceFork, Resource, system_resources, writer};
//! use macpak::resource::types;
//! use std::path::Path;
//!
//! // Create a resource fork with system resources
//! let mut fork = ResourceFork::new();
//! fork.add(system_resources::generate_cfrg("MyApp"));
//! fork.add(system_resources::generate_size());
//! fork.add(system_resources::generate_default_vers());
//!
//! // Add custom resources
//! fork.add(Resource::new(types::MENU, 128, vec![/* menu data */]));
//!
//! // Build and write
//! let data = fork.build().unwrap();
//! writer::apply_resources(Path::new("MyApp"), &data).unwrap();
//! ```

pub mod fork;
pub mod format;
pub mod registry;
pub mod resource;
pub mod system_resources;
pub mod writer;

// Re-export main types
pub use fork::ResourceFork;
pub use resource::Resource;
