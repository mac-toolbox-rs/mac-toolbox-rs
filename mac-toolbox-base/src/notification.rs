//! Asking for the user's attention from the background (the Notification
//! Manager, System 6 on).

use crate::sys;
use core::ptr;

/// A request for the user's attention: an icon flashes in the menu bar, and
/// the program has a mark in the Application menu, until this is dropped. The
/// program usually does that when it comes to the front.
///
/// ```rust,ignore
/// if !processes::is_in_front() {
///     self.notification = Notification::post(ICONS, true);
/// }
/// // On the resume event:
/// self.notification = None;
/// ```
#[must_use = "the request ends when it is dropped"]
pub struct Notification {
    record: *mut sys::NMRec,
    icon: sys::Handle,
}

impl Notification {
    /// With the small icon of the icon family `icons` (`ics#`, `ics4`, `ics8`;
    /// System 7 on, else only the mark shows), and with the user's alert
    /// sound or silent. `None` when there is no memory, and before System 6.
    pub fn post(icons: i16, sound: bool) -> Option<Self> {
        crate::main_thread::assert_main("notification::Notification::post");
        const NM_INSTALL: u16 = 0xA05E;
        const ICON_DISPATCH: u16 = 0xABC9;
        const SMALL_ICONS: u32 = 0xFF00;
        if !crate::compat::trap_available(NM_INSTALL) {
            return None;
        }
        // SAFETY: the record is ours, cleared and never moves; it is in the
        // queue from here to the drop at most.
        unsafe {
            let record = crate::mem::program_alloc(ptr::null_mut(), || {
                sys::NewPtrClear(size_of::<sys::NMRec>() as _) as *mut sys::NMRec
            });
            if record.is_null() {
                return None;
            }
            let mut this = Self { record, icon: ptr::null_mut() };
            if crate::compat::trap_available(ICON_DISPATCH)
                && crate::mem::guarded(|| sys::GetIconSuite(&mut this.icon, icons, SMALL_ICONS as _)) != 0
            {
                this.icon = ptr::null_mut();
            }
            (*record).qType = 8; // nmType
            (*record).nmMark = 1; // this program's item in the Application menu
            (*record).nmIcon = this.icon;
            // -1: the alert sound.
            (*record).nmSound = if sound { ptr::without_provenance_mut(usize::MAX) } else { ptr::null_mut() };
            // To take one out that is not in the queue is an error and no more.
            if sys::NMInstall(record) == 0 { Some(this) } else { None }
        }
    }
}

impl Drop for Notification {
    fn drop(&mut self) {
        // SAFETY: see `post`. Out of the queue nothing uses the two.
        unsafe {
            sys::NMRemove(self.record);
            if !self.icon.is_null() {
                sys::DisposeIconSuite(self.icon, 0);
            }
            sys::DisposePtr(self.record as sys::Ptr);
        }
    }
}
