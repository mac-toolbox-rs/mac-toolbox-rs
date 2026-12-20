//! Tuple-based ManagerSet implementations.
//!
//! This module provides `ManagerSet` implementations for tuples of managers,
//! enabling compile-time tracking of which managers have been initialized.
//!
//! The implementation uses a "cons list" approach where each new manager
//! is prepended to the existing set: `(NewManager, ExistingSet)`.

use super::traits::{Contains, HasManager, Manager, ManagerSet};

// ============================================================================
// ManagerSet for empty tuple (no managers)
// ============================================================================

impl ManagerSet for () {
    fn init_all() {
        // Nothing to initialize
    }

    fn shutdown_all() {}

    fn has<M: Manager>() -> bool {
        false
    }
}

// Any set contains the empty set
impl<S: ManagerSet> Contains<()> for S {}

// ============================================================================
// ManagerSet for cons-style tuple (Head, Tail)
// ============================================================================

impl<Head: Manager, Tail: ManagerSet> ManagerSet for (Head, Tail) {
    fn init_all() {
        // The tail first, then the head. The head's dependencies are in the
        // tail (the builder's `Contains` bounds see to that), so they must not
        // be initialized again here: InitGraf, InitWindows and the others are
        // to be called once.
        Tail::init_all();
        Head::init();
    }

    fn shutdown_all() {
        Head::shutdown();
        Tail::shutdown_all();
    }

    fn has<M: Manager>() -> bool {
        core::any::TypeId::of::<M>() == core::any::TypeId::of::<Head>() || Tail::has::<M>()
    }
}

// ============================================================================
// Blanket HasManager implementation for cons-lists
//
// This blanket impl enables custom managers to automatically inherit
// HasManager from their tail. This makes `#[derive(Manager)]` work:
// if `(NewManager, StandardManagers)` is created, it automatically
// has all the managers that `StandardManagers` has.
//
// The impl says: if the tail has manager M, then (Head, Tail) also has M.
// For the head manager itself, the derive macro generates a specific impl.
// ============================================================================

/// If the tail has manager M, then the cons-list also has M.
/// This enables transitivity: (A, (B, (C, ()))) has C if (B, (C, ())) has C.
impl<Head: Manager, Tail: ManagerSet + HasManager<M>, M: Manager> HasManager<M> for (Head, Tail) {}

// ============================================================================
// Note: HasManager impls for specific manager types
//
// The blanket impl above (HasManager<M> for (Head, Tail) where Tail: HasManager<M>)
// handles all the transitivity automatically. For example:
//
// - (WindowManager, (FontManager, (QuickDraw, ()))) has QuickDraw because
//   (FontManager, (QuickDraw, ())) has QuickDraw because
//   (QuickDraw, ()) has QuickDraw (via the "head IS M" case).
//
// The only thing we need is the base case: (M, Tail) has M.
// This is NOT handled by the blanket impl above (which only handles the tail case).
// We need a separate impl for the head case, but we can't add a second blanket
// impl due to overlapping rules.
//
// Solution: The "head IS M" case is implicitly handled by Rust's coherence:
// when M == Head, the blanket impl doesn't apply because Tail doesn't have
// HasManager<Head> (unless Head appears later in the list too).
//
// For the base case where the head IS the manager, we need to provide impls.
// These are the "leaf" impls at the bottom of each chain.
// ============================================================================

use super::core::{
    CursorManager, DialogManager, FontManager, MenuManager, QuickDraw, TextEdit, WindowManager,
};
use super::groups::StandardManagers;

// Base case impls: (Manager, Tail) has Manager (when Manager is the head)
// The blanket impl handles the transitivity, but we need base cases.
// We use concrete impls (not generic) to avoid overlapping with the blanket impl.

// QuickDraw base case - it's at the bottom of the standard chain
impl HasManager<QuickDraw> for (QuickDraw, ()) {}

// FontManager base case
impl HasManager<FontManager> for (FontManager, (QuickDraw, ())) {}

// WindowManager base case - appears in MinimalManagers
impl HasManager<WindowManager> for (WindowManager, (FontManager, (QuickDraw, ()))) {}

// For the larger chains, we only need base cases where the manager appears at the head.
// The blanket impl handles when it appears in the tail.

// MenuManager base case
impl HasManager<MenuManager>
    for (MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))
{
}

// TextEdit base case
impl HasManager<TextEdit>
    for (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ())))))
{
}

// DialogManager base case
impl HasManager<DialogManager>
    for (
        DialogManager,
        (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))),
    )
{
}

// CursorManager base case (head of StandardManagers)
impl HasManager<CursorManager> for StandardManagers {}

// ============================================================================
// Contains implementations for manager groups
// ============================================================================

// Every set contains itself (reflexive property)
impl Contains<StandardManagers> for StandardManagers {}

// StandardManagers contains all its nested types
impl Contains<(QuickDraw, ())> for StandardManagers {}
impl Contains<(FontManager, (QuickDraw, ()))> for StandardManagers {}
impl Contains<(WindowManager, (FontManager, (QuickDraw, ())))> for StandardManagers {}
impl Contains<(MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))> for StandardManagers {}
impl Contains<(TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ())))))>
    for StandardManagers
{
}
impl Contains<
    (
        DialogManager,
        (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))),
    ),
> for StandardManagers
{
}

// The network set: only without std (with std a program uses std::net).
mac_toolbox_core::__with_net! {
    use super::groups::NetworkManagers;
    use super::optional::OpenTransport;

    // OpenTransport base case (head of NetworkManagers)
    impl HasManager<OpenTransport> for NetworkManagers {}

    // Every set contains itself (reflexive property)
    impl Contains<NetworkManagers> for NetworkManagers {}

    // NetworkManagers contains StandardManagers and all its nested types
    impl Contains<StandardManagers> for NetworkManagers {}
    impl Contains<(QuickDraw, ())> for NetworkManagers {}
    impl Contains<(FontManager, (QuickDraw, ()))> for NetworkManagers {}
    impl Contains<(WindowManager, (FontManager, (QuickDraw, ())))> for NetworkManagers {}
    impl Contains<(MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))> for NetworkManagers {}
    impl Contains<(TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ())))))>
        for NetworkManagers
    {
    }
    impl Contains<
        (
            DialogManager,
            (TextEdit, (MenuManager, (WindowManager, (FontManager, (QuickDraw, ()))))),
        ),
    > for NetworkManagers
    {
    }
    // Note: Contains<StandardManagers> already covers this case since
    // StandardManagers is a type alias for the full tuple.
}
