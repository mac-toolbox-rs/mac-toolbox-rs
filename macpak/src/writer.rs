//! macOS resource fork writer.
//!
//! Writes resource fork data to the `..namedfork/rsrc` extended attribute
//! and sets Finder info to mark the file as an application.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

/// Write resource fork data to a file.
///
/// On macOS, this writes to the `..namedfork/rsrc` path which is the
/// resource fork extended attribute.
pub fn write_resource_fork(binary: &Path, data: &[u8]) -> io::Result<()> {
    let rsrc_path = format!("{}/..namedfork/rsrc", binary.display());

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&rsrc_path)?;

    file.write_all(data)?;
    file.flush()?;

    Ok(())
}

/// The size of a file's resource fork: 0 if it has none.
pub fn resource_fork_size(binary: &Path) -> u64 {
    std::fs::metadata(format!("{}/..namedfork/rsrc", binary.display()))
        .map(|m| m.len())
        .unwrap_or(0)
}

/// Set Finder info to mark the file as an application.
///
/// Sets type code to 'APPL' and creator to '????'.
pub fn set_finder_info(binary: &Path) -> io::Result<()> {
    set_finder_info_with_creator(binary, b"APPL", b"????")
}

/// Set Finder info with custom type and creator codes.
pub fn set_finder_info_with_creator(
    binary: &Path,
    file_type: &[u8; 4],
    creator: &[u8; 4],
) -> io::Result<()> {
    // Build the 32-byte Finder info structure
    let mut info = [0u8; 32];

    // Type code (bytes 0-3)
    info[0..4].copy_from_slice(file_type);
    // Creator code (bytes 4-7)
    info[4..8].copy_from_slice(creator);
    // Finder flags (bytes 8-9): set to 0x0100 (has been initialized)
    info[8] = 0x01;
    info[9] = 0x00;
    // Rest are zeroes (location, folder, etc.)

    let hex_string: String = info.iter().map(|b| format!("{:02X}", b)).collect();

    let status = Command::new("xattr")
        .args(["-wx", "com.apple.FinderInfo", &hex_string])
        .arg(binary)
        .status()?;

    if !status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            "xattr command failed",
        ));
    }

    Ok(())
}

/// Apply resource fork and Finder info to a binary.
///
/// This is the main entry point for packaging a Mac OS 9 application.
pub fn apply_resources(binary: &Path, resource_data: &[u8]) -> io::Result<()> {
    write_resource_fork(binary, resource_data)?;
    set_finder_info(binary)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::NamedTempFile;

    #[test]
    #[cfg(target_os = "macos")]
    fn test_write_resource_fork() {
        let temp = NamedTempFile::new().unwrap();
        let path = temp.path();

        // Write some test data to the resource fork
        let test_data = vec![0, 0, 1, 0, 0, 0, 1, 32]; // Minimal header-like data
        write_resource_fork(path, &test_data).unwrap();

        // Read it back
        let rsrc_path = format!("{}/..namedfork/rsrc", path.display());
        let read_data = fs::read(&rsrc_path).unwrap();
        assert_eq!(read_data, test_data);
        assert_eq!(resource_fork_size(path), 8);
        assert_eq!(resource_fork_size(NamedTempFile::new().unwrap().path()), 0);
    }
}
