//! macpak - Mac OS 9 Application Packaging Tool
//!
//! This crate provides tools for generating and writing Classic Mac OS
//! resource forks for PowerPC (PEF) applications.
//!
//! A `mac-toolbox-rs` build does not need it: there the linker step
//! (`tools/mac_link.py`) writes the whole resource fork, with the resources
//! the `mac-toolbox-rsrc` macros defined. This tool is for a PEF binary made
//! some other way. It leaves a file that already has a resource fork alone
//! unless told to replace it, since it would write only the system resources
//! below.
//!
//! # Features
//!
//! - Generate resource fork binary data without external tools
//! - Support for system resources (cfrg, SIZE, vers)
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
pub mod resource;
pub mod system_resources;
pub mod writer;

// Re-export main types
pub use fork::ResourceFork;
pub use resource::Resource;
