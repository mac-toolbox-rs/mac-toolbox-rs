//! Handle-based hash map.
//!
//! `HHashMap<K, V>` provides a simple hash map stored in relocatable memory,
//! using linear probing for collision resolution.

use core::cell::Cell;
use core::marker::PhantomData;
use core::mem;
use core::ptr;

use super::hash::HHash;
use crate::handle::{HandleError, RawHandle};

/// Default initial capacity for the hash map.
const DEFAULT_CAPACITY: usize = 16;

/// Load factor threshold for rehashing (75%).
const LOAD_FACTOR_NUMERATOR: usize = 3;
const LOAD_FACTOR_DENOMINATOR: usize = 4;

/// A bucket in the hash map.
#[derive(Clone, Copy)]
enum Bucket<K, V> {
    /// Empty bucket (never used or cleared after deletion).
    Empty,
    /// Tombstone (was occupied, now deleted).
    Tombstone,
    /// Occupied bucket with key-value pair.
    Occupied { key: K, value: V },
}

impl<K, V> Default for Bucket<K, V> {
    fn default() -> Self {
        Bucket::Empty
    }
}

/// A hash map stored in a relocatable handle.
///
/// `HHashMap<K, V>` provides key-value storage using Classic Mac OS Memory Manager
/// handles. Keys must implement `HHash` and `Eq` for hashing and comparison.
///
/// # Locking
///
/// Like other handle-based types, the map must be locked for access. The map
/// provides both guard-based access (`lock`/`lock_mut`) and convenience methods
/// that handle locking internally.
///
/// # Example
///
/// ```rust,ignore
/// use mac_toolbox::collections::HHashMap;
///
/// let mut map = HHashMap::<u32, u32>::new();
/// map.insert(1, 100);
/// map.insert(2, 200);
///
/// assert_eq!(map.get(&1), Some(100));
/// assert_eq!(map.len(), 2);
///
/// map.remove(&1);
/// assert!(!map.contains_key(&1));
/// ```
pub struct HHashMap<K, V> {
    /// The raw handle storing the bucket array.
    raw: RawHandle,
    /// Number of occupied buckets (not counting tombstones).
    len: Cell<usize>,
    /// Total capacity (number of buckets).
    capacity: Cell<usize>,
    _marker: PhantomData<(K, V)>,
}

impl<K, V> HHashMap<K, V>
where
    K: HHash + Eq + Copy,
    V: Copy,
{
    /// Create a new empty hash map with default capacity.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_new`](Self::try_new) for a fallible version.
    #[inline]
    pub fn new() -> Self {
        Self::try_new().expect("HHashMap::new: allocation failed")
    }

    /// Try to create a new empty hash map with default capacity.
    ///
    /// Returns `Err` if memory allocation fails.
    #[inline]
    pub fn try_new() -> Result<Self, HandleError> {
        Self::try_with_capacity(DEFAULT_CAPACITY)
    }

    /// Create a new empty hash map with the specified capacity.
    ///
    /// The capacity will be rounded up to the next power of two.
    ///
    /// # Panics
    ///
    /// Panics if memory allocation fails. Use [`try_with_capacity`](Self::try_with_capacity) for a fallible version.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self::try_with_capacity(capacity).expect("HHashMap::with_capacity: allocation failed")
    }

    /// Try to create a new empty hash map with the specified capacity.
    ///
    /// The capacity will be rounded up to the next power of two.
    /// Returns `Err` if memory allocation fails.
    pub fn try_with_capacity(capacity: usize) -> Result<Self, HandleError> {
        let capacity = capacity.max(4).next_power_of_two();
        let size = capacity * mem::size_of::<Bucket<K, V>>();
        let raw = RawHandle::try_new(size)?;

        // Initialize all buckets to Empty
        let ptr = raw.lock() as *mut Bucket<K, V>;
        for i in 0..capacity {
            unsafe {
                ptr::write(ptr.add(i), Bucket::Empty);
            }
        }
        raw.unlock();

        Ok(HHashMap {
            raw,
            len: Cell::new(0),
            capacity: Cell::new(capacity),
            _marker: PhantomData,
        })
    }

    /// Returns the number of elements in the map.
    #[inline]
    pub fn len(&self) -> usize {
        self.len.get()
    }

    /// Returns true if the map contains no elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    /// Returns the current capacity of the map.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.capacity.get()
    }

    /// Lock the handle and return an immutable reference guard.
    #[inline]
    pub fn lock(&self) -> HHashMapRef<'_, K, V> {
        let ptr = self.raw.lock() as *const Bucket<K, V>;
        HHashMapRef { map: self, ptr }
    }

    /// Lock the handle and return a mutable reference guard.
    #[inline]
    pub fn lock_mut(&mut self) -> HHashMapRefMut<'_, K, V> {
        let ptr = self.raw.lock() as *mut Bucket<K, V>;
        HHashMapRefMut { map: self, ptr }
    }

    /// Move the handle high in the heap, then lock for access.
    #[inline]
    pub fn lock_high(&self) -> HHashMapRef<'_, K, V> {
        let ptr = self.raw.lock_high() as *const Bucket<K, V>;
        HHashMapRef { map: self, ptr }
    }

    /// Move the handle high in the heap, then lock for mutable access.
    #[inline]
    pub fn lock_high_mut(&mut self) -> HHashMapRefMut<'_, K, V> {
        let ptr = self.raw.lock_high() as *mut Bucket<K, V>;
        HHashMapRefMut { map: self, ptr }
    }

    /// Compute the bucket index for a key.
    #[inline]
    fn bucket_index(&self, key: &K) -> usize {
        let hash = key.hhash() as usize;
        // Use capacity - 1 as mask (capacity is always power of two)
        hash & (self.capacity.get() - 1)
    }

    /// Insert a key-value pair into the map.
    ///
    /// If the key already exists, the value is updated and the old value is returned.
    /// Returns `None` if this is a new key.
    ///
    /// # Panics
    ///
    /// Panics when the entry cannot be stored: the table is full and there
    /// is no memory to grow it. [`try_insert`](Self::try_insert) gives an
    /// `Err` instead.
    #[track_caller]
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.try_insert(key, value).expect("Failed to insert into HHashMap")
    }

    /// Try to insert a key-value pair into the map.
    ///
    /// Returns `Ok(Some(old_value))` if the key existed, `Ok(None)` if new.
    /// The table grows when it is three quarters full; when there is no
    /// memory for that, the entry still goes into a free bucket of the table
    /// as it is. `Err` (and the map unchanged) only when the entry could not
    /// be stored: no free bucket and no memory to grow.
    pub fn try_insert(&mut self, key: K, value: V) -> Result<Option<V>, HandleError> {
        let grown = if self.needs_grow() { self.rehash() } else { Ok(()) };
        let ptr = self.raw.lock() as *mut Bucket<K, V>;
        let placed = unsafe { place(ptr, self.capacity.get(), &self.len, key, value) };
        self.raw.unlock();
        stored(placed, grown)
    }

    /// Whether the table is at its load factor (three quarters full), so
    /// that an insert first grows it.
    #[inline]
    fn needs_grow(&self) -> bool {
        self.len.get() >= self.capacity.get() * LOAD_FACTOR_NUMERATOR / LOAD_FACTOR_DENOMINATOR
    }

    /// Get the value associated with a key.
    ///
    /// Returns `Some(value)` if the key exists, `None` otherwise.
    pub fn get(&self, key: &K) -> Option<V> {
        let capacity = self.capacity.get();
        let mut index = self.bucket_index(key);

        let ptr = self.raw.lock() as *const Bucket<K, V>;

        for _ in 0..capacity {
            let bucket = unsafe { &*ptr.add(index) };

            match bucket {
                Bucket::Empty => {
                    self.raw.unlock();
                    return None;
                }
                Bucket::Tombstone => {
                    // Continue searching
                }
                Bucket::Occupied {
                    key: ref existing_key,
                    value,
                } => {
                    if existing_key == key {
                        let v = *value;
                        self.raw.unlock();
                        return Some(v);
                    }
                }
            }

            index = (index + 1) & (capacity - 1);
        }

        self.raw.unlock();
        None
    }

    /// Check if the map contains a key.
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Remove a key from the map.
    ///
    /// Returns `Some(value)` if the key existed, `None` otherwise.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let capacity = self.capacity.get();
        let mut index = self.bucket_index(key);

        let ptr = self.raw.lock() as *mut Bucket<K, V>;

        for _ in 0..capacity {
            let bucket = unsafe { &mut *ptr.add(index) };

            match bucket {
                Bucket::Empty => {
                    self.raw.unlock();
                    return None;
                }
                Bucket::Tombstone => {
                    // Continue searching
                }
                Bucket::Occupied {
                    key: ref existing_key,
                    value,
                } => {
                    if existing_key == key {
                        let v = *value;
                        *bucket = Bucket::Tombstone;
                        self.len.set(self.len.get() - 1);
                        self.raw.unlock();
                        return Some(v);
                    }
                }
            }

            index = (index + 1) & (capacity - 1);
        }

        self.raw.unlock();
        None
    }

    /// Clear all entries from the map.
    pub fn clear(&mut self) {
        let capacity = self.capacity.get();
        let ptr = self.raw.lock() as *mut Bucket<K, V>;

        for i in 0..capacity {
            unsafe {
                ptr::write(ptr.add(i), Bucket::Empty);
            }
        }

        self.len.set(0);
        self.raw.unlock();
    }

    /// Rehash the map to a larger capacity.
    ///
    /// Allocates the larger bucket array as a second handle and moves every
    /// entry across, so no entry is lost however many there are, and the
    /// stack holds no copy of the entries. If the new handle cannot be
    /// allocated the map is left exactly as it was and `Err` is returned.
    fn rehash(&mut self) -> Result<(), HandleError> {
        let old_capacity = self.capacity.get();
        let new_capacity = old_capacity
            .checked_mul(2)
            .ok_or(HandleError::OutOfMemory)?;
        let new_size = new_capacity
            .checked_mul(mem::size_of::<Bucket<K, V>>())
            .ok_or(HandleError::OutOfMemory)?;
        let new_raw = RawHandle::try_new(new_size)?;

        // Both blocks are locked while entries are copied: nothing here
        // allocates, so neither can move, but locking keeps that true.
        let src = self.raw.lock() as *const Bucket<K, V>;
        let dst = new_raw.lock() as *mut Bucket<K, V>;
        for i in 0..new_capacity {
            unsafe { ptr::write(dst.add(i), Bucket::Empty) };
        }
        let mask = new_capacity - 1;
        let mut count = 0;
        for i in 0..old_capacity {
            if let Bucket::Occupied { key, value } = unsafe { ptr::read(src.add(i)) } {
                let mut index = key.hhash() as usize & mask;
                // The new array is at most half full, so an empty bucket is found.
                while let Bucket::Occupied { .. } = unsafe { &*dst.add(index) } {
                    index = (index + 1) & mask;
                }
                unsafe { ptr::write(dst.add(index), Bucket::Occupied { key, value }) };
                count += 1;
            }
        }
        new_raw.unlock();
        self.raw.unlock();

        // The old bucket array is disposed when `_old` drops.
        let _old = mem::replace(&mut self.raw, new_raw);
        self.capacity.set(new_capacity);
        self.len.set(count);
        Ok(())
    }

    /// Apply a function to the map while locked.
    #[inline]
    pub fn with<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&HHashMapRef<'_, K, V>) -> R,
    {
        let guard = self.lock();
        f(&guard)
    }

    /// Apply a function to the map while mutably locked.
    #[inline]
    pub fn with_mut<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut HHashMapRefMut<'_, K, V>) -> R,
    {
        let mut guard = self.lock_mut();
        f(&mut guard)
    }

    /// Move the handle high in the heap without locking.
    #[inline]
    pub fn move_high(&self) {
        self.raw.move_high();
    }
}

impl<K, V> Drop for HHashMap<K, V> {
    fn drop(&mut self) {
        // RawHandle's Drop will dispose the handle
    }
}

// ============================================================================
// HHashMapRef - Immutable locked access
// ============================================================================

/// An immutable reference guard for `HHashMap`.
///
/// This locks the handle and provides read access. When dropped,
/// the handle is automatically unlocked.
pub struct HHashMapRef<'a, K, V> {
    map: &'a HHashMap<K, V>,
    ptr: *const Bucket<K, V>,
}

impl<'a, K, V> HHashMapRef<'a, K, V>
where
    K: HHash + Eq + Copy,
    V: Copy,
{
    /// Get the value associated with a key.
    pub fn get(&self, key: &K) -> Option<V> {
        let capacity = self.map.capacity.get();
        let hash = key.hhash() as usize;
        let mut index = hash & (capacity - 1);

        for _ in 0..capacity {
            let bucket = unsafe { &*self.ptr.add(index) };

            match bucket {
                Bucket::Empty => return None,
                Bucket::Tombstone => {}
                Bucket::Occupied {
                    key: ref existing_key,
                    value,
                } => {
                    if existing_key == key {
                        return Some(*value);
                    }
                }
            }

            index = (index + 1) & (capacity - 1);
        }

        None
    }

    /// Check if the map contains a key.
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Returns the number of elements.
    #[inline]
    pub fn len(&self) -> usize {
        self.map.len.get()
    }

    /// Returns true if empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.map.len.get() == 0
    }

    /// Iterate over key-value pairs.
    pub fn iter(&self) -> impl Iterator<Item = (K, V)> + '_ {
        let capacity = self.map.capacity.get();
        (0..capacity).filter_map(move |i| {
            let bucket = unsafe { &*self.ptr.add(i) };
            if let Bucket::Occupied { key, value } = bucket {
                Some((*key, *value))
            } else {
                None
            }
        })
    }
}

impl<K, V> Drop for HHashMapRef<'_, K, V> {
    #[inline]
    fn drop(&mut self) {
        self.map.raw.unlock();
    }
}

// ============================================================================
// HHashMapRefMut - Mutable locked access
// ============================================================================

/// A mutable reference guard for `HHashMap`.
///
/// This locks the handle and provides read/write access. When dropped,
/// the handle is automatically unlocked.
pub struct HHashMapRefMut<'a, K, V> {
    map: &'a mut HHashMap<K, V>,
    ptr: *mut Bucket<K, V>,
}

impl<'a, K, V> HHashMapRefMut<'a, K, V>
where
    K: HHash + Eq + Copy,
    V: Copy,
{
    /// Get the value associated with a key.
    pub fn get(&self, key: &K) -> Option<V> {
        let capacity = self.map.capacity.get();
        let hash = key.hhash() as usize;
        let mut index = hash & (capacity - 1);

        for _ in 0..capacity {
            let bucket = unsafe { &*self.ptr.add(index) };

            match bucket {
                Bucket::Empty => return None,
                Bucket::Tombstone => {}
                Bucket::Occupied {
                    key: ref existing_key,
                    value,
                } => {
                    if existing_key == key {
                        return Some(*value);
                    }
                }
            }

            index = (index + 1) & (capacity - 1);
        }

        None
    }

    /// Check if the map contains a key.
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Insert a key-value pair, as [`HHashMap::insert`]: the old value of
    /// the key, or `None` for a new key. The table grows as it does there;
    /// the guard's view follows it.
    ///
    /// # Panics
    ///
    /// Panics when the entry cannot be stored (the table is full and there
    /// is no memory to grow it). [`try_insert`](Self::try_insert) gives an
    /// `Err` instead.
    #[track_caller]
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.try_insert(key, value).expect("Failed to insert into HHashMap")
    }

    /// Try to insert a key-value pair, as [`HHashMap::try_insert`]: `Err`,
    /// and the map unchanged, only when the entry could not be stored.
    ///
    /// When the table grows, the handle is unlocked for it (another handle
    /// takes its place), then the new one is locked and the guard's pointer
    /// updated, whether or not the grow worked.
    pub fn try_insert(&mut self, key: K, value: V) -> Result<Option<V>, HandleError> {
        let grown = if self.map.needs_grow() {
            self.map.raw.unlock();
            let grown = self.map.rehash();
            self.ptr = self.map.raw.lock() as *mut Bucket<K, V>;
            grown
        } else {
            Ok(())
        };
        let placed = unsafe { place(self.ptr, self.map.capacity.get(), &self.map.len, key, value) };
        stored(placed, grown)
    }

    /// Remove a key from the map.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let capacity = self.map.capacity.get();
        let hash = key.hhash() as usize;
        let mut index = hash & (capacity - 1);

        for _ in 0..capacity {
            let bucket = unsafe { &mut *self.ptr.add(index) };

            match bucket {
                Bucket::Empty => return None,
                Bucket::Tombstone => {}
                Bucket::Occupied {
                    key: ref existing_key,
                    value,
                } => {
                    if existing_key == key {
                        let v = *value;
                        *bucket = Bucket::Tombstone;
                        self.map.len.set(self.map.len.get() - 1);
                        return Some(v);
                    }
                }
            }

            index = (index + 1) & (capacity - 1);
        }

        None
    }

    /// Returns the number of elements.
    #[inline]
    pub fn len(&self) -> usize {
        self.map.len.get()
    }

    /// Returns true if empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.map.len.get() == 0
    }

    /// Iterate over key-value pairs.
    pub fn iter(&self) -> impl Iterator<Item = (K, V)> + '_ {
        let capacity = self.map.capacity.get();
        (0..capacity).filter_map(move |i| {
            let bucket = unsafe { &*self.ptr.add(i) };
            if let Bucket::Occupied { key, value } = bucket {
                Some((*key, *value))
            } else {
                None
            }
        })
    }
}

impl<K, V> Drop for HHashMapRefMut<'_, K, V> {
    #[inline]
    fn drop(&mut self) {
        self.map.raw.unlock();
    }
}

// ============================================================================
// Inserting, for the map and its locked view. At the end (see the crate's
// note on panic locations).
// ============================================================================

/// Puts `key` and `value` into the bucket array at `ptr` (`capacity`
/// buckets, `len` occupied): over the old value of the same key (`Some(Some(old))`),
/// else into the first tombstone or empty bucket on the probe path
/// (`Some(None)`, and `len` counts it). `None` when every bucket holds
/// another key: nothing is stored.
///
/// # Safety
///
/// `ptr` points to `capacity` initialized buckets, locked for the call.
#[inline]
unsafe fn place<K: HHash + Eq + Copy, V: Copy>(
    ptr: *mut Bucket<K, V>,
    capacity: usize,
    len: &Cell<usize>,
    key: K,
    value: V,
) -> Option<Option<V>> {
    let mask = capacity - 1;
    let mut index = key.hhash() as usize & mask;
    let mut free: Option<usize> = None;
    for _ in 0..capacity {
        match unsafe { &mut *ptr.add(index) } {
            Bucket::Empty => {
                free = Some(free.unwrap_or(index));
                break;
            }
            Bucket::Tombstone => {
                if free.is_none() {
                    free = Some(index);
                }
            }
            Bucket::Occupied { key: existing, value: old } => {
                if *existing == key {
                    return Some(Some(core::mem::replace(old, value)));
                }
            }
        }
        index = (index + 1) & mask;
    }
    let at = free?;
    unsafe { ptr::write(ptr.add(at), Bucket::Occupied { key, value }) };
    len.set(len.get() + 1);
    Some(None)
}

/// The result of an insert: what `place` gave, or, when nothing could be
/// stored, the error of the grow that failed (out of memory).
#[inline]
fn stored<V>(placed: Option<Option<V>>, grown: Result<(), HandleError>) -> Result<Option<V>, HandleError> {
    match placed {
        Some(old) => Ok(old),
        None => Err(grown.err().unwrap_or(HandleError::OutOfMemory)),
    }
}
