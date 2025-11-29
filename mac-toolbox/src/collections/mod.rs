//! Handle-based collection types.
//!
//! This module provides collection types that use relocatable memory (handles)
//! for storage, similar to the standard library's `alloc::collections` but
//! designed for Classic Mac OS memory management.
//!
//! # Types
//!
//! - [`HVec<T>`]: Growable array, similar to `Vec<T>`
//! - [`HHashMap<K, V>`]: Hash map with linear probing
//! - [`HString`]: MacRoman-encoded string with Pascal string support
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::collections::{HVec, HHashMap, HString};
//!
//! // Vector
//! let mut v = HVec::new();
//! v.push(1);
//! v.push(2);
//!
//! // Hash map
//! let mut map = HHashMap::new();
//! map.insert(1, "one");
//!
//! // String
//! let s = HString::from_utf8("Hello, Mac!");
//! ```

mod hash;
mod hashmap;
mod string;
mod vec;

pub use self::hash::{fnv1a_hash, fnv1a_mix, HHash};
pub use self::hashmap::{HHashMap, HHashMapRef, HHashMapRefMut};
pub use self::string::{HString, HStringRef, HStringRefMut};
pub use self::vec::{HVec, HVecBuilder, HVecIntoIter, HVecIter, HVecIterMut, HVecRef, HVecRefMut};

// Re-export the hvec! macro so it can be used as `collections::hvec!`
#[doc(inline)]
pub use crate::hvec;
