//! System resource generators for Mac OS 9 applications.
//!
//! These resources are required for proper application execution:
//! - `cfrg` (Code Fragment): Describes the PowerPC code fragment
//! - `SIZE`: Memory requirements and application flags
//! - `vers`: Version information

use std::io::Write;

use crate::format::WriteBigEndian;
use crate::resource::{types, Resource};

/// Generate a cfrg (Code Fragment) resource for a PowerPC application.
///
/// The cfrg resource tells the Code Fragment Manager how to load the application's
/// code from the data fork.
pub fn generate_cfrg(fragment_name: &str) -> Resource {
    let mut data = Vec::new();

    // Header (32 bytes)
    data.write_u32(0).unwrap(); // Reserved1
    data.write_u32(0).unwrap(); // Reserved2
    data.write_u32(1).unwrap(); // Version: 1
    data.write_u32(0).unwrap(); // Reserved3
    data.write_u32(0).unwrap(); // Reserved4
    data.write_u32(0).unwrap(); // Reserved5
    data.write_u32(0).unwrap(); // Reserved6
    data.write_u32(1).unwrap(); // Fragment count: 1

    // Fragment descriptor
    data.write_all(b"pwpc").unwrap(); // Architecture: PowerPC
    data.write_u32(0).unwrap(); // Update level: 0 (CodeWarrior-compatible)
    data.write_u32(0).unwrap(); // Current version: 0
    data.write_u32(0).unwrap(); // Old def version: 0
    data.write_u32(0x0001_0000).unwrap(); // Stack size: 64KB
    data.write_u32(0x0000_0101).unwrap(); // Flags: kApplicationCFrag | kIsLib
    data.write_u32(0).unwrap(); // Offset: 0 (from start of data fork)
    data.write_u32(0).unwrap(); // Length: 0 (entire data fork)
    data.write_u32(0).unwrap(); // Reserved7
    data.write_u32(0x0000_003C).unwrap(); // Reserved8: 0x3C

    // Fragment name (Pascal string with null padding)
    data.write_pstring(fragment_name).unwrap();
    data.write_u8(0).unwrap(); // Null padding

    Resource::new(types::CFRG, 0, data)
}

/// Generate a SIZE resource with default memory requirements.
///
/// The SIZE resource specifies memory partition sizes and application flags.
pub fn generate_size() -> Resource {
    generate_size_with_memory(384 * 1024, 384 * 1024)
}

/// Generate a SIZE resource with custom memory requirements.
///
/// # Arguments
/// * `preferred` - Preferred memory partition size in bytes
/// * `minimum` - Minimum memory partition size in bytes
pub fn generate_size_with_memory(preferred: u32, minimum: u32) -> Resource {
    let mut data = Vec::new();

    // Flags (16 bits):
    // 0x58E0 = is32BitCompatible | acceptSuspendResumeEvents |
    //          canBackground | doesActivateOnFGSwitch | onlyBackground
    data.write_u16(0x58E0).unwrap();

    // Preferred memory size
    data.write_u32(preferred).unwrap();

    // Minimum memory size
    data.write_u32(minimum).unwrap();

    Resource::new(types::SIZE, -1, data)
}

/// Generate a vers (version) resource.
///
/// # Arguments
/// * `major` - Major version number (0-99)
/// * `minor` - Minor version number (0-9)
/// * `short_version` - Short version string (e.g., "1.0")
/// * `long_version` - Long version string (e.g., "1.0, Mac OS PowerPC App")
pub fn generate_vers(major: u8, minor: u8, short_version: &str, long_version: &str) -> Resource {
    let mut data = Vec::new();

    // BCD version: major in high nibble of first byte
    data.write_u8(major).unwrap();
    // Minor in high nibble, bug fix in low nibble
    data.write_u8(minor << 4).unwrap();
    // Release stage: 0x80 = final
    data.write_u8(0x80).unwrap();
    // Non-release version: 0
    data.write_u8(0x00).unwrap();
    // Region code: 0 = USA
    data.write_u16(0).unwrap();

    // Short version string (Pascal string)
    data.write_pstring(short_version).unwrap();

    // Long version string (Pascal string)
    data.write_pstring(long_version).unwrap();

    Resource::new(types::VERS, 1, data)
}

/// Generate default version resource for Mac OS PowerPC applications.
pub fn generate_default_vers() -> Resource {
    generate_vers(1, 0, "1.0", "1.0, Mac OS PowerPC App")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cfrg_generation() {
        let cfrg = generate_cfrg("TestApp");
        assert_eq!(cfrg.type_code, types::CFRG);
        assert_eq!(cfrg.id, 0);
        // Check header version field (bytes 8-11)
        assert_eq!(&cfrg.data[8..12], &[0, 0, 0, 1]);
        // Check architecture (bytes 32-35)
        assert_eq!(&cfrg.data[32..36], b"pwpc");
    }

    #[test]
    fn test_size_generation() {
        let size = generate_size();
        assert_eq!(size.type_code, types::SIZE);
        assert_eq!(size.id, -1);
        assert_eq!(size.data.len(), 10); // 2 bytes flags + 4 bytes preferred + 4 bytes minimum
    }

    #[test]
    fn test_vers_generation() {
        let vers = generate_vers(2, 5, "2.5", "Version 2.5");
        assert_eq!(vers.type_code, types::VERS);
        assert_eq!(vers.id, 1);
        assert_eq!(vers.data[0], 2); // Major
        assert_eq!(vers.data[1], 0x50); // Minor << 4
    }
}
