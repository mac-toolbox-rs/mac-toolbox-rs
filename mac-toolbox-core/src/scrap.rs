//! The clipboard that programs share (the Scrap Manager's desk scrap).
//!
//! For text the user edits, `TextEditHandle`'s `cut`, `copy` and `paste`
//! with [`textedit::scrap_to_desk`](crate::textedit::scrap_to_desk) and
//! [`scrap_from_desk`](crate::textedit::scrap_from_desk) are enough. This is
//! for text that is in no text field.

use crate::error::{OsError, OsResult};
use crate::sys;

/// Put text (MacRoman bytes, lines ended by Return) on the clipboard in place
/// of what was there (`ZeroScrap`, `PutScrap` with the type `TEXT`). TextEdit
/// gets it too, for `TextEditHandle::paste`, unless it is longer than
/// TextEdit takes (32,767 bytes). An error when there is no memory for it (in
/// the low-space state too); the clipboard is then empty, or, when only
/// TextEdit's copy failed, has the text.
#[inline]
pub fn put_text(text: &[u8]) -> OsResult<()> {
    const TEXT: u32 = u32::from_be_bytes(*b"TEXT");
    const MEM_FULL: i32 = -108;
    crate::main_thread::assert_main("scrap::put_text");
    let zeroed = unsafe { sys::ZeroScrap() };
    if zeroed != 0 {
        return Err(OsError(zeroed as i16));
    }
    // Safety: `text` is borrowed for the call, which only reads it.
    let put = crate::mem::program_alloc(MEM_FULL, || unsafe {
        sys::PutScrap(text.len() as i32, TEXT as _, text.as_ptr() as sys::Ptr) as i32
    });
    if put != 0 {
        return Err(OsError(put as i16));
    }
    if text.len() <= i16::MAX as usize {
        return crate::textedit::scrap_from_desk();
    }
    Ok(())
}

/// The text on the clipboard (`GetScrap`), in a handle of its own; `None`
/// when there is none, or no memory for it.
#[inline]
pub fn text() -> Option<crate::handle::RawHandle> {
    const TEXT: u32 = u32::from_be_bytes(*b"TEXT");
    crate::main_thread::assert_main("scrap::text");
    // All the formats together: the text is no longer than that. From temporary
    // memory where there is some, so that a long text needs no room in the
    // application's partition.
    // Safety: the call gives the Scrap Manager's own record, read at once.
    let most = unsafe { (*sys::InfoScrap()).scrapSize };
    let block = crate::handle::RawHandle::try_new_large(most.max(0) as usize).ok()?;
    let mut offset = 0;
    // Safety: a handle of ours, which the call makes as large as the text.
    let size = crate::mem::program_alloc(-108, || unsafe { sys::GetScrap(block.as_raw(), TEXT as _, &mut offset) as i32 });
    if size > 0 { Some(block) } else { None }
}
