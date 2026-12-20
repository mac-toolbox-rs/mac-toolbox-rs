//! Which volume a path names: pure code (no Toolbox call), host-tested.
//!
//! The rules are the C library's (`__mac_path` in clang-retro-mac-sdk's
//! `runtime/libc/path.c`), so a path means the same volume here as in
//! `std::fs`: a path with a `/` is a POSIX path, whose first component is
//! the volume when it starts with `/` (`/Macintosh HD/Folder`), and which
//! is relative to the current folder otherwise; a path without `/` is a Mac
//! path, whose part before the first `:` is the volume (`Macintosh
//! HD:Folder`), and which is relative when it starts with `:` or has no `:`.

/// The volume part of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumePart<'a> {
    /// A relative path: the current folder's volume (the default volume).
    Current,
    /// A volume name as the Mac writes it (a POSIX path's first component
    /// with each `:` made `/`, as the C library does: `/` in a Mac name is
    /// `:` in a POSIX one).
    Named(&'a [u8], bool),
    /// `/` alone, or an empty name: no volume.
    None,
}

impl VolumePart<'_> {
    /// Writes the name, with the `:` after it that makes it a volume
    /// name for the File Manager, into `out` (a Pascal string's
    /// characters): the length, or `None` when it does not fit.
    #[inline]
    pub fn write_name(&self, out: &mut [u8]) -> Option<usize> {
        let VolumePart::Named(name, posix) = *self else { return None };
        if name.len() + 1 > out.len() {
            return None;
        }
        for (o, &b) in out.iter_mut().zip(name) {
            *o = if posix && b == b':' { b'/' } else { b };
        }
        out[name.len()] = b':';
        Some(name.len() + 1)
    }
}

/// The volume part of `path` (its bytes, as `std::fs` passes them on).
#[inline]
pub fn volume_part(path: &[u8]) -> VolumePart<'_> {
    if path.contains(&b'/') {
        if path.first() != Some(&b'/') {
            return VolumePart::Current;
        }
        let rest = &path[path.iter().position(|&b| b != b'/').unwrap_or(path.len())..];
        let name = &rest[..rest.iter().position(|&b| b == b'/').unwrap_or(rest.len())];
        if name.is_empty() {
            return VolumePart::None;
        }
        return VolumePart::Named(name, true);
    }
    match path.iter().position(|&b| b == b':') {
        None | Some(0) => VolumePart::Current,
        Some(at) => VolumePart::Named(&path[..at], false),
    }
}
