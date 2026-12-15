//! Hashing trait and FNV-1a implementation for HHashMap.
//!
//! This provides a simple, no_std-compatible hashing infrastructure.

/// A trait for types that can be hashed.
///
/// This is similar to `core::hash::Hash` but simpler and self-contained.
pub trait HHash {
    /// Compute a 32-bit hash of this value.
    fn hhash(&self) -> u32;
}

/// FNV-1a hash constants.
const FNV_OFFSET_BASIS: u32 = 2166136261;
const FNV_PRIME: u32 = 16777619;

/// Compute FNV-1a hash of a byte slice.
#[inline]
pub fn fnv1a_hash(bytes: &[u8]) -> u32 {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in bytes {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Mix additional bytes into an existing hash.
#[inline]
pub fn fnv1a_mix(hash: u32, bytes: &[u8]) -> u32 {
    let mut h = hash;
    for &byte in bytes {
        h ^= byte as u32;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

// ============================================================================
// HHash implementations for primitive types
// ============================================================================

impl HHash for u8 {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&[*self])
    }
}

impl HHash for i8 {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&[*self as u8])
    }
}

impl HHash for u16 {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&self.to_le_bytes())
    }
}

impl HHash for i16 {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&self.to_le_bytes())
    }
}

impl HHash for u32 {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&self.to_le_bytes())
    }
}

impl HHash for i32 {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&self.to_le_bytes())
    }
}

impl HHash for u64 {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&self.to_le_bytes())
    }
}

impl HHash for i64 {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&self.to_le_bytes())
    }
}

impl HHash for usize {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&self.to_le_bytes())
    }
}

impl HHash for isize {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&self.to_le_bytes())
    }
}

impl HHash for bool {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&[*self as u8])
    }
}

impl HHash for char {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(&(*self as u32).to_le_bytes())
    }
}

impl HHash for &[u8] {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(self)
    }
}

impl HHash for &str {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(self.as_bytes())
    }
}

// Fixed-size array implementations
impl<const N: usize> HHash for [u8; N] {
    #[inline]
    fn hhash(&self) -> u32 {
        fnv1a_hash(self)
    }
}

// Tuple implementations for common sizes
impl<A: HHash, B: HHash> HHash for (A, B) {
    #[inline]
    fn hhash(&self) -> u32 {
        let h = self.0.hhash();
        fnv1a_mix(h, &self.1.hhash().to_le_bytes())
    }
}

impl<A: HHash, B: HHash, C: HHash> HHash for (A, B, C) {
    #[inline]
    fn hhash(&self) -> u32 {
        let h = self.0.hhash();
        let h = fnv1a_mix(h, &self.1.hhash().to_le_bytes());
        fnv1a_mix(h, &self.2.hhash().to_le_bytes())
    }
}
