// expect: ok
// Control: everything here must compile.
use mac_toolbox::collections::{HHashMap, HVec, MacString, StringHandle};
use mac_toolbox::handle::{Handle, Hrc, Pinned, RawHandle};
use mac_toolbox::p;
fn main() {
    let mut h = RawHandle::new_clear(64);
    {
        let mut locked = h.lock_high_mut();
        std::thread::scope(|s| {
            for part in locked.chunks_mut(16) {
                s.spawn(move || part.fill(1));
            }
        });
    }
    {
        let r = h.lock();
        let _ = r[0];
    }
    h.with_bytes(|a| h.with_bytes(|b| a.len() + b.len()));
    h.make_purgeable();
    h.make_non_purgeable();
    h.move_high();
    h.resize(128).unwrap();
    let p: Pinned<[u8]> = h.pin();
    let t = std::thread::spawn(move || p.len());
    let _ = t.join();
    let mut v: HVec<u32> = HVec::new();
    v.push(1);
    {
        let mut g = v.lock_mut();
        g.push(2);
        for x in g.iter_mut() {
            *x += 1;
        }
    }
    for x in &v.lock() {
        let _ = *x;
    }
    let _sum: u32 = v.with(|s| s.iter().sum());
    let pv: Pinned<[u32]> = v.pin();
    let v: HVec<u32> = pv.unpin();
    let mut hh: Handle<u64> = Handle::new(7);
    hh.with_mut(|x| *x += 1);
    let _ = hh.with(|a| hh.with(|b| *a + *b));
    let _ = hh.try_lock().map(|g| *g);
    hh.make_purgeable();
    hh.make_non_purgeable();
    let ph: Pinned<u64> = hh.pin();
    let _hh: Handle<u64> = ph.unpin();
    let rc = Hrc::new(5u8);
    let rc2 = rc.clone();
    {
        let a = rc.lock();
        let b = rc2.lock();
        let _ = (*a, *b, rc.try_lock_mut().is_none());
    }
    *rc2.lock_mut() += 1;
    let mut s = StringHandle::from_pstr(p!("abc"));
    s.lock_mut().push(b'd');
    let _ = s.with(|t| t.len());
    let mut m = MacString::from_macroman(b"x");
    m.lock_high_mut().push(b'y');
    let mut map: HHashMap<u8, u8> = HHashMap::new();
    map.lock_mut().insert(1, 2);
    let _ = map.get(&1);
    drop(v);
}
