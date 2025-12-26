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
//! - [`StringHandle`]: MacRoman-encoded Pascal string in relocatable memory
//!
//! # Example
//!
//! ```rust,ignore
//! use mac_toolbox::collections::{HVec, HHashMap, StringHandle};
//! use mac_toolbox::p;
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
//! // String from Pascal string literal
//! let s = StringHandle::from_pstr(p!("Hello, Mac!"));
//! ```

mod hash;
mod hashmap;
mod macstring;
mod string;
mod vec;

pub use self::hash::{fnv1a_hash, fnv1a_mix, HHash};
pub use self::hashmap::{HHashMap, HHashMapRef, HHashMapRefMut};
pub use self::macstring::{MacString, MacStringRef, MacStringRefMut};
#[cfg(feature = "utf8")]
pub use self::macstring::MacStringChars;
pub use self::string::{StringHandle, StringHandleRef, StringHandleRefMut, MAX_LEN};
#[cfg(feature = "utf8")]
pub use self::string::StringHandleChars;
#[allow(deprecated)]
pub use self::string::HString;
pub use self::vec::{HVec, HVecBuilder, HVecIntoIter, HVecIter, HVecIterMut, HVecRef, HVecRefMut};

// Re-export the hvec! macro so it can be used as `collections::hvec!`
#[doc(inline)]
pub use crate::hvec;
