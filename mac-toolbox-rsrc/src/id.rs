//! Type-safe resource ID wrappers.
//!
//! Resource IDs in Classic Mac OS are 16-bit signed integers. These wrappers
//! add type safety so you can't accidentally pass a menu ID where a dialog ID
//! is expected.

use core::marker::PhantomData;

/// A type-safe resource ID wrapper.
///
/// The type parameter `R` indicates the resource type (Menu, Dialog, etc.)
/// This prevents accidentally passing a menu ID where a dialog ID is expected.
///
/// # Example
///
/// ```rust,ignore
/// let menu_id: ResourceId<Menu> = ResourceId::new(128);
/// let dialog_id: ResourceId<Dialog> = ResourceId::new(128);
///
/// // These are different types, can't be confused
/// load_menu(menu_id);      // OK
/// load_dialog(dialog_id);  // OK
/// // load_menu(dialog_id); // Compile error!
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ResourceId<R> {
    id: i16,
    _marker: PhantomData<R>,
}

impl<R> ResourceId<R> {
    /// Create a new resource ID.
    #[inline]
    pub const fn new(id: i16) -> Self {
        Self {
            id,
            _marker: PhantomData,
        }
    }

    /// Get the raw ID value.
    #[inline]
    pub const fn get(self) -> i16 {
        self.id
    }
}

impl<R> core::fmt::Debug for ResourceId<R> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ResourceId").field(&self.id).finish()
    }
}

// ============================================================================
// Resource Type Markers
// ============================================================================

/// Marker type for MENU resources.
#[derive(Debug, Clone, Copy)]
pub struct Menu;

/// Marker type for MBAR (menu bar) resources.
#[derive(Debug, Clone, Copy)]
pub struct MenuBar;

/// Marker type for WIND (window template) resources.
#[derive(Debug, Clone, Copy)]
pub struct Window;

/// Marker type for DLOG (dialog template) resources.
#[derive(Debug, Clone, Copy)]
pub struct Dialog;

/// Marker type for DITL (dialog item list) resources.
#[derive(Debug, Clone, Copy)]
pub struct DialogItems;

/// Marker type for ALRT (alert template) resources.
#[derive(Debug, Clone, Copy)]
pub struct Alert;

/// Marker type for STR# (string list) resources.
#[derive(Debug, Clone, Copy)]
pub struct StringList;

/// Marker type for vers (version) resources.
#[derive(Debug, Clone, Copy)]
pub struct Version;

/// Marker type for ICON resources (32x32 1-bit).
#[derive(Debug, Clone, Copy)]
pub struct Icon;

/// Marker type for ICN# resources (32x32 1-bit with mask).
#[derive(Debug, Clone, Copy)]
pub struct IconMask;

/// Marker type for icl8 resources (32x32 8-bit color).
#[derive(Debug, Clone, Copy)]
pub struct IconColor8;

/// Marker type for ics# resources (16x16 with mask).
#[derive(Debug, Clone, Copy)]
pub struct SmallIcon;

/// Marker type for icl4 resources (32x32 4-bit color).
#[derive(Debug, Clone, Copy)]
pub struct IconColor4;

/// Marker type for ics8 resources (16x16 8-bit color).
#[derive(Debug, Clone, Copy)]
pub struct SmallIconColor8;

/// Marker type for ics4 resources (16x16 4-bit color).
#[derive(Debug, Clone, Copy)]
pub struct SmallIconColor4;

/// Marker type for BNDL (Finder bundle) resources.
#[derive(Debug, Clone, Copy)]
pub struct Bundle;

/// Marker type for CNTL (control template) resources.
#[derive(Debug, Clone, Copy)]
pub struct Control;

// ============================================================================
// Type Aliases for Convenience
// ============================================================================

/// A menu resource ID.
pub type MenuId = ResourceId<Menu>;

/// A menu bar resource ID.
pub type MenuBarId = ResourceId<MenuBar>;

/// A window resource ID.
pub type WindowId = ResourceId<Window>;

/// A dialog resource ID.
pub type DialogId = ResourceId<Dialog>;

/// A dialog item list resource ID.
pub type DialogItemsId = ResourceId<DialogItems>;

/// An alert resource ID.
pub type AlertId = ResourceId<Alert>;

/// A string list resource ID.
pub type StringListId = ResourceId<StringList>;

/// A version resource ID.
pub type VersionId = ResourceId<Version>;

/// An icon resource ID.
pub type IconId = ResourceId<Icon>;

/// A control resource ID.
pub type ControlId = ResourceId<Control>;
