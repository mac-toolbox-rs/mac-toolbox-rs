//! random_bytes: random numbers through both versions of getrandom (std, no
//! `unsafe`). The checks go to the console.

#![forbid(unsafe_code)]

use mac_toolbox_getrandom::fill;

fn main() {
    let mut passed = 0;
    let mut check = |name: &str, first: [u8; 600], second: [u8; 600], ok: bool| {
        // Every part of the 600 bytes is set, and no two runs are the same.
        let set = first.chunks(50).all(|part| part.iter().any(|&byte| byte != 0));
        let ones: u32 = first.iter().map(|byte| byte.count_ones()).sum();
        let good = ok && set && first != second && (2100..2700).contains(&ones);
        println!("{} {name}: {ones} of 4800 bits are set", if good { "PASS" } else { "FAIL" });
        passed += good as u32;
    };
    let (mut first, mut second) = ([0; 600], [0; 600]);
    let ok = fill(&mut first) && fill(&mut second);
    check("fill", first, second, ok);

    let ok = getrandom02::getrandom(&mut first).is_ok() && getrandom02::getrandom(&mut second).is_ok();
    check("getrandom 0.2", first, second, ok);

    let ok = getrandom04::fill(&mut first).is_ok() && getrandom04::fill(&mut second).is_ok();
    check("getrandom 0.4", first, second, ok);

    println!("RESULT {passed}/3 {}", if passed == 3 { "PASS" } else { "FAIL" });
    std::process::exit(if passed == 3 { 0 } else { 1 });
}
