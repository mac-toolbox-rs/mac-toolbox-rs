//! The memory plan (feature `std`): the program declares a 768 KiB pool and
//! two threads with `mac_memory!`, the linker computes the SIZE resource from
//! them, and the program prints what the C library made of it, uses a
//! temporary buffer of 1 MiB outside the partition, checks that buffers of
//! many sizes start at a multiple of 16, and quits with the number of failed
//! checks as its exit status.
//!
//! Build: cargo build -p mac-toolbox-core --features std --example mem_plan --release
//!        --target powerpc-apple-macos9 -Zbuild-std=std,panic_abort
#![forbid(unsafe_code)]

use mac_toolbox_core::mac_memory;
use mac_toolbox_core::memplan::{memory_info, MemoryConfig, TempBuffer, REPORT};

mac_memory!(MemoryConfig::new().pool_kb(768).pool_min_kb(256).threads(2).flags(REPORT));

fn main() {
    let i = memory_info();
    println!(
        "mem_plan: pool {} free {} toolbox {} workers {} mode {} reason {}",
        i.pool, i.pool_free, i.toolbox, i.workers, i.mode, i.mode_reason
    );
    let v: Vec<u8> = vec![7; 300 * 1024];
    let mut failures = 0;
    match TempBuffer::new(1024 * 1024) {
        Some(mut b) => {
            b[1024 * 1024 - 1] = 9;
            let sum: u32 = b.iter().map(|&x| x as u32).sum();
            println!("mem_plan: temp buffer {} bytes, sum {}", b.len(), sum);
            if sum != 9 {
                failures += 1;
            }
        }
        None => println!("mem_plan: no temporary memory"),
    }
    // Kept together, so that each starts where the one before leaves it. The
    // last byte of each is written, and the others must stay zero.
    let sizes = [0, 1, 2, 15, 16, 17, 30, 100, 1001, 4098];
    let mut buffers: Vec<TempBuffer> = sizes.into_iter().filter_map(TempBuffer::new).collect();
    let aligned = buffers.iter().filter(|b| b.as_ptr() as usize % TempBuffer::ALIGN == 0).count();
    println!("mem_plan: {aligned} of {} buffers aligned", buffers.len());
    for b in &mut buffers {
        if let Some(last) = b.last_mut() {
            *last = 5;
        }
    }
    let whole = |b: &TempBuffer| b.iter().map(|&x| x as u32).sum::<u32>() == if b.is_empty() { 0 } else { 5 };
    if aligned != buffers.len() || !buffers.iter().all(whole) {
        failures += 1;
    }
    drop(buffers);
    // A thread needs the Thread Manager (System 7, or System 6 with the
    // extension): without it, as on a Macintosh Plus with System 3, the sum
    // is made on the main thread.
    let v = std::sync::Arc::new(v);
    let sum = |v: &[u8]| v.iter().map(|&x| x as u32).sum::<u32>();
    let w = v.clone();
    let s = match std::thread::Builder::new().spawn(move || sum(&w)) {
        Ok(h) => h.join().unwrap_or(0),
        Err(e) => {
            println!("mem_plan: no thread ({e})");
            sum(&v)
        }
    };
    if s != 7 * 300 * 1024 {
        failures += 1;
    }
    let j = memory_info();
    println!("mem_plan: thread sum {} workers {} live {} peak {}", s, j.workers, j.live, j.peak_live);
    println!("mem_plan done {}", failures);
    // The exit status is the number of failed checks (0: all passed).
    std::process::exit(failures)
}
