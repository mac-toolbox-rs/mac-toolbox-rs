use std::env;
use std::path::PathBuf;

fn main() {
    // Paths to LLVM project
    let llvm_root = env::var("LLVM_ROOT")
        .unwrap_or_else(|_| "../llvm-project".to_string());

    let cincludes = format!(
        "{}/macos-classic/Interfaces&Libraries/Interfaces/CIncludes",
        llvm_root
    );
    let compat_header = format!(
        "{}/build/lib/clang/20/include/MacHeadersCompat.h",
        llvm_root
    );

    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed={}", compat_header);

    let resource_dir = format!(
        "{}/build/lib/clang/20",
        llvm_root
    );

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        // Use custom clang for powerpc-apple-classic target
        .clang_arg("--target=powerpc-apple-classic")
        // Tell clang where its resource directory is (for MacHeadersCompat.h)
        .clang_arg(format!("-resource-dir={}", resource_dir))
        // Include paths for Mac headers
        .clang_arg(format!("-I{}", cincludes))
        // Allowlist only the functions we need (start small)
        .allowlist_function("SysBeep")
        .allowlist_function("Delay")
        .allowlist_function("TickCount")
        .allowlist_function("ExitToShell")
        // Memory Manager - Pointer operations
        .allowlist_function("NewPtr")
        .allowlist_function("NewPtrClear")
        .allowlist_function("DisposePtr")
        .allowlist_function("GetPtrSize")
        .allowlist_function("SetPtrSize")
        .allowlist_function("MemError")
        // Memory Manager - Handle operations
        .allowlist_function("NewHandle")
        .allowlist_function("NewHandleClear")
        .allowlist_function("DisposeHandle")
        .allowlist_function("GetHandleSize")
        .allowlist_function("SetHandleSize")
        .allowlist_function("HLock")
        .allowlist_function("HUnlock")
        .allowlist_function("HLockHi")
        .allowlist_function("MoveHHi")
        .allowlist_function("HPurge")
        .allowlist_function("HNoPurge")
        // Memory Manager - Utilities
        .allowlist_function("BlockMoveData")
        .allowlist_function("BlockMove")
        .allowlist_function("MaxMem")
        .allowlist_function("FreeMem")
        .allowlist_function("CompactMem")
        // Allowlist core types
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
        // Generate default implementations where possible
        .derive_default(true)
        // Use core instead of std for no_std compatibility
        .use_core()
        // Generate bindings
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
