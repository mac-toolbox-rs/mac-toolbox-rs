fn main() {
    #[cfg(feature = "bindgen")]
    generate_bindings();
}

#[cfg(feature = "bindgen")]
fn generate_bindings() {
    use std::env;
    use std::path::PathBuf;

    let llvm_root = env::var("LLVM_ROOT").unwrap_or_else(|_| "../llvm-project".to_string());

    let cincludes = format!(
        "{}/macos-classic/Interfaces&Libraries/Interfaces/CIncludes",
        llvm_root
    );
    let resource_dir = format!("{}/build/lib/clang/20", llvm_root);

    println!("cargo:rerun-if-changed=wrapper.h");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg("--target=powerpc-apple-classic")
        .clang_arg(format!("-resource-dir={}", resource_dir))
        .clang_arg(format!("-I{}", cincludes))
        // Override C types to be 32-bit (PowerPC target is always 32-bit)
        // This ensures correct types even when bindgen runs on a 64-bit host
        .raw_line("// 32-bit C type definitions for PowerPC Mac OS")
        .raw_line("pub type c_char = i8;")
        .raw_line("pub type c_schar = i8;")
        .raw_line("pub type c_uchar = u8;")
        .raw_line("pub type c_short = i16;")
        .raw_line("pub type c_ushort = u16;")
        .raw_line("pub type c_int = i32;")
        .raw_line("pub type c_uint = u32;")
        .raw_line("pub type c_long = i32;")
        .raw_line("pub type c_ulong = u32;")
        .raw_line("pub type c_longlong = i64;")
        .raw_line("pub type c_ulonglong = u64;")
        .raw_line("pub type c_void = core::ffi::c_void;")
        .raw_line("")
        .ctypes_prefix("crate")
        // Allowlist functions
        .allowlist_function("SysBeep")
        .allowlist_function("Delay")
        .allowlist_function("TickCount")
        .allowlist_function("ExitToShell")
        .allowlist_function("NewPtr")
        .allowlist_function("NewPtrClear")
        .allowlist_function("DisposePtr")
        .allowlist_function("GetPtrSize")
        .allowlist_function("SetPtrSize")
        .allowlist_function("MemError")
        .allowlist_function("NewHandle")
        .allowlist_function("NewHandleClear")
        .allowlist_function("NewHandleSys")
        .allowlist_function("NewHandleSysClear")
        .allowlist_function("TempNewHandle")
        .allowlist_function("TempMaxMem")
        .allowlist_function("TempFreeMem")
        .allowlist_function("DisposeHandle")
        .allowlist_function("GetHandleSize")
        .allowlist_function("SetHandleSize")
        .allowlist_function("HLock")
        .allowlist_function("HUnlock")
        .allowlist_function("HLockHi")
        .allowlist_function("MoveHHi")
        .allowlist_function("HPurge")
        .allowlist_function("HNoPurge")
        .allowlist_function("HGetState")
        .allowlist_function("HSetState")
        .allowlist_function("RecoverHandle")
        .allowlist_function("BlockMoveData")
        .allowlist_function("BlockMove")
        .allowlist_function("MaxMem")
        .allowlist_function("FreeMem")
        .allowlist_function("CompactMem")
        // QuickDraw functions
        .allowlist_function("InitGraf")
        // Allowlist types
        .allowlist_type("OSErr")
        .allowlist_type("OSStatus")
        .allowlist_type("Handle")
        .allowlist_type("Ptr")
        .allowlist_type("Size")
        .allowlist_type("OSType")
        .allowlist_type("Boolean")
        .allowlist_type("UInt8")
        .allowlist_type("UInt16")
        .allowlist_type("UInt32")
        .allowlist_type("SInt8")
        .allowlist_type("SInt16")
        .allowlist_type("SInt32")
        // QuickDraw types
        .allowlist_type("Pattern")
        .allowlist_type("Point")
        .allowlist_type("Rect")
        .allowlist_type("BitMap")
        .allowlist_type("Cursor")
        .allowlist_type("GrafPtr")
        .allowlist_type("QDGlobals")
        // Skip layout tests for types that contain pointers because bindgen
        // runs on 64-bit host but target is 32-bit PowerPC (pointer size mismatch)
        .layout_tests(false)
        // Add PartialEq/Eq derives for Pattern type
        .derive_partialeq(true)
        .derive_eq(true)
        .derive_default(true)
        .use_core()
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
