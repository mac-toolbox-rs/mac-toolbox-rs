/// Compact the application heap.
///
/// The Memory Manager will move unlocked relocatable blocks to create
/// the largest possible contiguous free block. Returns the size of the
/// largest contiguous free block after compaction.
///
/// # Arguments
///
/// * `needed` - The amount of contiguous space needed. The Memory Manager
///   will stop compacting once this much space is available.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::compact_mem;
/// let largest_block = compact_mem(0); // Compact as much as possible
/// ```
#[inline(always)]
pub fn compact_mem(needed: usize) -> usize {
    crate::main_thread::assert_main("mem::compact_mem");
    unsafe { mac_toolbox_sys::CompactMem(needed as mac_toolbox_sys::Size) as usize }
}

/// Get the total amount of free memory in the application heap.
///
/// This includes both relocatable and non-relocatable free space,
/// but the memory may be fragmented.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::free_mem;
/// let free = free_mem();
/// ```
#[inline(always)]
pub fn free_mem() -> usize {
    crate::main_thread::assert_main("mem::free_mem");
    unsafe { mac_toolbox_sys::FreeMem() as usize }
}

/// Get the size of the largest contiguous free block.
///
/// Also compacts memory and returns the amount of additional space
/// that could be obtained by purging.
///
/// # Arguments
///
/// * `grow` - If provided, will be set to the amount of additional space
///   available by purging purgeable blocks.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::max_mem;
/// let mut purgeable = 0;
/// let largest = max_mem(Some(&mut purgeable));
/// ```
#[inline(always)]
pub fn max_mem(grow: Option<&mut usize>) -> usize {
    crate::main_thread::assert_main("mem::max_mem");
    let mut grow_val: mac_toolbox_sys::Size = 0;
    let result = unsafe { mac_toolbox_sys::MaxMem(&mut grow_val) };
    if let Some(g) = grow {
        *g = grow_val as usize;
    }
    result as usize
}

/// Bytes kept free for a window (`NewWindow`, `GetNewWindow`): its record,
/// regions and title, with a margin. See [`has_room`].
pub const ROOM_WINDOW: usize = 1024;
/// Bytes kept free for a control (`NewControl`, `GetNewControl`).
pub const ROOM_CONTROL: usize = 512;
/// Bytes kept free for a TextEdit record (`TENew`, `TEStyleNew`).
pub const ROOM_TEXT_EDIT: usize = 768;
/// Bytes kept free for a dialog or an alert (`GetNewDialog`, `Alert`): the
/// dialog record, its item list and the TextEdit record of its texts.
pub const ROOM_DIALOG: usize = 2048;

/// True when a block of `bytes` can be had now (the Memory Manager compacts
/// and purges the heap to find it, as it would for the real request): a
/// trial `NewHandle` that is given back at once.
///
/// The Toolbox's own constructors (`NewWindow`, `NewControl`, `TENew`,
/// `GetNewDialog`, the alerts) do not check their allocations: on the 64K
/// ROM of the Macintosh 128K and 512K, and on later ROMs for some of them, a
/// full heap is a system error rather than a nil result. The framework's
/// constructors ask this first, with the `ROOM_*` sizes above, and give
/// `None` (or their documented failure value) when the answer is no.
#[inline]
pub fn has_room(bytes: usize) -> bool {
    crate::main_thread::assert_main("mem::has_room");
    let bytes = bytes.min(mac_toolbox_sys::Size::MAX as usize) as mac_toolbox_sys::Size;
    unsafe {
        let trial = mac_toolbox_sys::NewHandle(bytes);
        if trial.is_null() {
            false
        } else {
            mac_toolbox_sys::DisposeHandle(trial);
            true
        }
    }
}

/// Purge the application heap: every unlocked purgeable block is released
/// (`PurgeMem`), until `needed` contiguous bytes are free (`usize::MAX` for
/// all). A pinned block (`handle::Pinned`) or a lent one is locked and
/// unpurgeable, and stays.
#[inline]
pub fn purge_mem(needed: usize) {
    crate::main_thread::assert_main("mem::purge_mem");
    let needed = needed.min(mac_toolbox_sys::Size::MAX as usize) as mac_toolbox_sys::Size;
    unsafe { mac_toolbox_sys::PurgeMem(needed) }
}

/// How far the application heap can still grow, in bytes: from its end
/// (low-memory `HeapEnd`) to its limit (`ApplLimit`), above which the stack
/// is. The heap starts small and grows on demand, so free memory is
/// [`free_mem`] plus this. Reads low memory only: no compaction, no purge
/// (unlike [`max_mem`]). 0 on PowerPC, where the heap is made whole.
#[inline]
pub fn heap_growth_room() -> usize {
    #[cfg(target_arch = "m68k")]
    unsafe {
        let end = core::ptr::read_volatile(0x114 as *const u32);
        let limit = core::ptr::read_volatile(0x130 as *const u32);
        (limit & 0x00FF_FFFF).saturating_sub(end & 0x00FF_FFFF) as usize
    }
    #[cfg(not(target_arch = "m68k"))]
    {
        0
    }
}
