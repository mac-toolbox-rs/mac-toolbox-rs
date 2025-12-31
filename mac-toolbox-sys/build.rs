fn main() {
    // Emit library search paths for linking
    // The XCOFF static glue libraries are in PPCLibraries
    let llvm_root = std::env::var("LLVM_ROOT").unwrap_or_else(|_| {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let workspace_root = std::path::PathBuf::from(&manifest_dir)
            .parent()
            .unwrap()
            .to_path_buf();
        workspace_root
            .parent()
            .unwrap()
            .join("llvm-project")
            .to_string_lossy()
            .to_string()
    });

    // Path to PPCLibraries containing XCOFF static glue (.o files)
    // Use symlink to avoid the & character in "Interfaces&Libraries" path
    let toolchain_root = llvm_root.replace("/llvm-project", "");
    let ppc_libs = format!(
        "{}/mac-classic-sdk/InterfacesAndLibraries/Libraries/PPCLibraries",
        toolchain_root
    );

    // Link XCOFF object files directly as object files (not archives)
    // These are the static glue wrappers for Open Transport
    println!(
        "cargo:rustc-link-arg={}/OpenTransportAppPPC.o",
        ppc_libs
    );
    println!(
        "cargo:rustc-link-arg={}/OpenTptInetPPC.o",
        ppc_libs
    );

    // Add shared library search path and link against OpenTransport libraries
    // These PEF shared libraries provide the *Priv functions that the XCOFF glue calls
    let shared_libs = format!(
        "{}/mac-classic-sdk/InterfacesAndLibraries/Libraries/SharedLibraries",
        toolchain_root
    );
    println!("cargo:rustc-link-search={}", shared_libs);
    println!("cargo:rustc-link-lib=OpenTransportLib");
    println!("cargo:rustc-link-lib=OpenTptInternetLib");

    #[cfg(feature = "bindgen")]
    generate_bindings();
}

#[cfg(feature = "bindgen")]
fn generate_bindings() {
    use std::env;
    use std::path::PathBuf;

    // Resolve LLVM_ROOT relative to the workspace root (parent of mac-toolbox-sys)
    let llvm_root = env::var("LLVM_ROOT").unwrap_or_else(|_| {
        let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
        let workspace_root = PathBuf::from(&manifest_dir).parent().unwrap().to_path_buf();
        workspace_root
            .parent()
            .unwrap()
            .join("llvm-project")
            .to_string_lossy()
            .to_string()
    });

    // Use symlink to avoid the & character in "Interfaces&Libraries" path
    let toolchain_root = llvm_root.replace("/llvm-project", "");
    let cincludes = format!(
        "{}/mac-classic-sdk/InterfacesAndLibraries/Interfaces/CIncludes",
        toolchain_root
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
        // QuickDraw drawing - pen
        .allowlist_function("MoveTo")
        .allowlist_function("Move")
        .allowlist_function("MacLineTo")
        .allowlist_function("LineTo")
        .allowlist_function("Line")
        .allowlist_function("PenSize")
        .allowlist_function("PenMode")
        .allowlist_function("PenPat")
        .allowlist_function("PenNormal")
        .allowlist_function("GetPen")
        // QuickDraw drawing - rectangles
        .allowlist_function("MacFrameRect")
        .allowlist_function("FrameRect")
        .allowlist_function("PaintRect")
        .allowlist_function("MacFillRect")
        .allowlist_function("FillRect")
        .allowlist_function("EraseRect")
        .allowlist_function("MacInvertRect")
        .allowlist_function("InvertRect")
        .allowlist_function("MacSetRect")
        .allowlist_function("SetRect")
        .allowlist_function("MacOffsetRect")
        .allowlist_function("OffsetRect")
        .allowlist_function("MacInsetRect")
        .allowlist_function("InsetRect")
        // QuickDraw drawing - ovals
        .allowlist_function("FrameOval")
        .allowlist_function("PaintOval")
        .allowlist_function("FillOval")
        .allowlist_function("EraseOval")
        .allowlist_function("InvertOval")
        // QuickDraw drawing - round rectangles
        .allowlist_function("FrameRoundRect")
        .allowlist_function("PaintRoundRect")
        .allowlist_function("FillRoundRect")
        .allowlist_function("EraseRoundRect")
        .allowlist_function("InvertRoundRect")
        // QuickDraw ports
        .allowlist_function("MacSetPort")
        .allowlist_function("SetPort")
        .allowlist_function("GetPort")
        .allowlist_function("OpenPort")
        .allowlist_function("ClosePort")
        .allowlist_function("InitPort")
        .allowlist_function("SetPortBits")
        .allowlist_function("PortSize")
        .allowlist_function("MovePortTo")
        // QuickDraw clipping
        .allowlist_function("SetClip")
        .allowlist_function("GetClip")
        .allowlist_function("ClipRect")
        // QuickDraw coordinate conversion
        .allowlist_function("GlobalToLocal")
        .allowlist_function("LocalToGlobal")
        // Window Manager functions
        .allowlist_function("InitWindows")
        .allowlist_function("NewWindow")
        .allowlist_function("NewCWindow")
        .allowlist_function("GetNewWindow")
        .allowlist_function("GetNewCWindow")
        .allowlist_function("DisposeWindow")
        .allowlist_function("CloseWindow")
        .allowlist_function("MacShowWindow")
        .allowlist_function("ShowWindow")
        .allowlist_function("HideWindow")
        .allowlist_function("SelectWindow")
        .allowlist_function("BringToFront")
        .allowlist_function("SendBehind")
        .allowlist_function("FrontWindow")
        .allowlist_function("MacFindWindow")
        .allowlist_function("FindWindow")
        .allowlist_function("SetWTitle")
        .allowlist_function("GetWTitle")
        .allowlist_function("MacMoveWindow")
        .allowlist_function("MoveWindow")
        .allowlist_function("SizeWindow")
        .allowlist_function("GrowWindow")
        .allowlist_function("DragWindow")
        .allowlist_function("ZoomWindow")
        .allowlist_function("TrackGoAway")
        .allowlist_function("TrackBox")
        .allowlist_function("InvalRect")
        .allowlist_function("InvalRgn")
        .allowlist_function("ValidRect")
        .allowlist_function("ValidRgn")
        .allowlist_function("BeginUpdate")
        .allowlist_function("EndUpdate")
        .allowlist_function("SetWRefCon")
        .allowlist_function("GetWRefCon")
        .allowlist_function("DrawGrowIcon")
        .allowlist_function("GetWindowPort")
        .allowlist_function("SetPortWindowPort")
        // Color QuickDraw functions
        .allowlist_function("RGBForeColor")
        .allowlist_function("RGBBackColor")
        .allowlist_function("GetForeColor")
        .allowlist_function("GetBackColor")
        .allowlist_function("InvertColor")
        .allowlist_function("RealColor")
        .allowlist_function("SetCPixel")
        .allowlist_function("GetCPixel")
        // Font Manager functions
        .allowlist_function("InitFonts")
        .allowlist_function("GetFNum")
        .allowlist_function("GetFontName")
        .allowlist_function("TextFont")
        .allowlist_function("TextSize")
        .allowlist_function("TextFace")
        .allowlist_function("TextMode")
        .allowlist_function("DrawChar")
        .allowlist_function("DrawString")
        .allowlist_function("DrawText")
        .allowlist_function("CharWidth")
        .allowlist_function("StringWidth")
        .allowlist_function("TextWidth")
        // Menu Manager functions
        .allowlist_function("InitMenus")
        .allowlist_function("NewMenu")
        .allowlist_function("GetMenu")
        .allowlist_function("DisposeMenu")
        .allowlist_function("AppendMenu")
        .allowlist_function("InsertMenu")
        .allowlist_function("DeleteMenu")
        .allowlist_function("DrawMenuBar")
        .allowlist_function("ClearMenuBar")
        .allowlist_function("MenuSelect")
        .allowlist_function("HiliteMenu")
        // Dialog Manager functions
        .allowlist_function("InitDialogs")
        .allowlist_function("NewDialog")
        .allowlist_function("GetNewDialog")
        .allowlist_function("DisposeDialog")
        .allowlist_function("Alert")
        .allowlist_function("StopAlert")
        .allowlist_function("NoteAlert")
        .allowlist_function("CautionAlert")
        .allowlist_function("ModalDialog")
        .allowlist_function("IsDialogEvent")
        .allowlist_function("DialogSelect")
        .allowlist_function("ParamText")
        // Control Manager functions
        .allowlist_function("NewControl")
        .allowlist_function("GetNewControl")
        .allowlist_function("DisposeControl")
        .allowlist_function("KillControls")
        .allowlist_function("GetControlValue")
        .allowlist_function("SetControlValue")
        .allowlist_function("GetControlMinimum")
        .allowlist_function("SetControlMinimum")
        .allowlist_function("GetControlMaximum")
        .allowlist_function("SetControlMaximum")
        .allowlist_function("ShowControl")
        .allowlist_function("HideControl")
        .allowlist_function("DrawControls")
        .allowlist_function("Draw1Control")
        .allowlist_function("HiliteControl")
        .allowlist_function("FindControl")
        .allowlist_function("TrackControl")
        .allowlist_function("TestControl")
        .allowlist_function("GetControlTitle")
        .allowlist_function("SetControlTitle")
        .allowlist_function("GetControlReference")
        .allowlist_function("SetControlReference")
        .allowlist_function("MoveControl")
        .allowlist_function("SizeControl")
        .allowlist_function("UpdateControls")
        .allowlist_function("SetControlAction")
        .allowlist_function("GetControlAction")
        // TextEdit functions
        .allowlist_function("TEInit")
        .allowlist_function("TENew")
        .allowlist_function("TEDispose")
        .allowlist_function("TESetText")
        .allowlist_function("TEGetText")
        .allowlist_function("TEIdle")
        .allowlist_function("TEClick")
        .allowlist_function("TEKey")
        .allowlist_function("TECut")
        .allowlist_function("TECopy")
        .allowlist_function("TEPaste")
        .allowlist_function("TEDelete")
        .allowlist_function("TEUpdate")
        .allowlist_function("TEActivate")
        .allowlist_function("TEDeactivate")
        .allowlist_function("TESetSelect")
        .allowlist_function("TECalText")
        .allowlist_function("TEAutoView")
        .allowlist_function("TESelView")
        .allowlist_function("TEPinScroll")
        .allowlist_function("TEFeatureFlag")
        // Styled TextEdit functions
        .allowlist_function("TEStyleNew")
        .allowlist_function("TESetStyle")
        .allowlist_function("TEGetStyle")
        .allowlist_function("TEContinuousStyle")
        .allowlist_function("TEStylePaste")
        .allowlist_function("TENumStyles")
        // Event Manager functions
        .allowlist_function("Button")
        .allowlist_function("StillDown")
        .allowlist_function("WaitMouseUp")
        .allowlist_function("GetMouse")
        .allowlist_function("GetKeys")
        .allowlist_function("EventAvail")
        .allowlist_function("GetNextEvent")
        .allowlist_function("WaitNextEvent")
        .allowlist_function("FlushEvents")
        .allowlist_function("GetCaretTime")
        .allowlist_function("GetDblTime")
        // Cursor functions
        .allowlist_function("InitCursor")
        .allowlist_function("SetCursor")
        .allowlist_function("GetCursor")
        .allowlist_function("HideCursor")
        .allowlist_function("ShowCursor")
        .allowlist_function("ObscureCursor")
        // System environment functions
        .allowlist_function("SysEnvirons")
        .allowlist_function("Gestalt")
        // Date/Time functions
        .allowlist_function("GetDateTime")
        .allowlist_function("SetDateTime")
        .allowlist_function("ReadDateTime")
        .allowlist_function("SecondsToDate")
        .allowlist_function("DateToSeconds")
        // Tool Utilities
        .allowlist_function("Random")
        .allowlist_function("BitTst")
        .allowlist_function("BitSet")
        .allowlist_function("BitClr")
        .allowlist_function("HiWord")
        .allowlist_function("LoWord")
        // Text Utilities - String list access
        .allowlist_function("GetIndString")
        // ========================================
        // Open Transport - Core Functions
        // ========================================
        // OT Initialization (base names - libraries export these, not InContext variants)
        .allowlist_function("InitOpenTransport")
        .allowlist_function("CloseOpenTransport")
        // Endpoint lifecycle
        .allowlist_function("OTOpenEndpoint")
        .allowlist_function("OTAsyncOpenEndpoint")
        .allowlist_function("OTCloseProvider")
        // Endpoint configuration
        .allowlist_function("OTCreateConfiguration")
        .allowlist_function("OTDestroyConfiguration")
        // Mode control
        .allowlist_function("OTSetSynchronous")
        .allowlist_function("OTSetAsynchronous")
        .allowlist_function("OTSetBlocking")
        .allowlist_function("OTSetNonBlocking")
        .allowlist_function("OTIsSynchronous")
        .allowlist_function("OTIsBlocking")
        // Binding
        .allowlist_function("OTBind")
        .allowlist_function("OTUnbind")
        .allowlist_function("OTGetProtAddress")
        // TCP Connection
        .allowlist_function("OTConnect")
        .allowlist_function("OTRcvConnect")
        .allowlist_function("OTListen")
        .allowlist_function("OTAccept")
        .allowlist_function("OTSndDisconnect")
        .allowlist_function("OTRcvDisconnect")
        .allowlist_function("OTSndOrderlyDisconnect")
        .allowlist_function("OTRcvOrderlyDisconnect")
        // Data transfer
        .allowlist_function("OTSnd")
        .allowlist_function("OTRcv")
        // UDP datagram
        .allowlist_function("OTSndUData")
        .allowlist_function("OTRcvUData")
        .allowlist_function("OTRcvUDErr")
        // Event handling
        .allowlist_function("OTLook")
        .allowlist_function("OTCountDataBytes")
        .allowlist_function("OTGetEndpointState")
        .allowlist_function("OTGetEndpointInfo")
        // Options
        .allowlist_function("OTOptionManagement")
        // Memory
        .allowlist_function("OTAlloc")
        .allowlist_function("OTFree")
        // Notifier
        .allowlist_function("OTInstallNotifier")
        .allowlist_function("OTRemoveNotifier")
        // ========================================
        // Open Transport - TCP/IP Provider Functions
        // ========================================
        // Address utilities
        .allowlist_function("OTInitInetAddress")
        .allowlist_function("OTInitDNSAddress")
        .allowlist_function("OTInetStringToHost")
        .allowlist_function("OTInetHostToString")
        // Interface info
        .allowlist_function("OTInetGetInterfaceInfo")
        // DNS Services
        // Note: OTOpenInternetServices is declared in headers but the library
        // exports OTOpenInternetServicesPriv - we declare that manually in dns.rs
        .allowlist_function("OTInetStringToAddress")
        .allowlist_function("OTInetAddressToName")
        .allowlist_function("OTInetSysInfo")
        .allowlist_function("OTInetMailExchange")
        .allowlist_function("OTInetQuery")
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
        // Block Point - we provide our own u32-based definition for correct ABI
        .blocklist_type("Point")
        .allowlist_type("Rect")
        .allowlist_type("BitMap")
        .allowlist_type("Cursor")
        .allowlist_type("GrafPort")
        .allowlist_type("GrafPtr")
        .allowlist_type("QDGlobals")
        .allowlist_type("RgnHandle")
        // Window Manager types
        .allowlist_type("WindowPtr")
        .allowlist_type("WindowRef")
        .allowlist_type("WindowRecord")
        .allowlist_type("WindowPeek")
        // Color QuickDraw types
        .allowlist_type("RGBColor")
        .allowlist_type("ColorSpec")
        .allowlist_type("CTabHandle")
        .allowlist_type("PixMap")
        .allowlist_type("PixMapPtr")
        .allowlist_type("PixMapHandle")
        .allowlist_type("CGrafPtr")
        .allowlist_type("CWindowPtr")
        // Event Manager types
        .allowlist_type("EventRecord")
        .allowlist_type("EventMask")
        .allowlist_type("KeyMap")
        // Menu Manager types
        .allowlist_type("MenuHandle")
        .allowlist_type("MenuRef")
        // Dialog Manager types
        .allowlist_type("DialogPtr")
        .allowlist_type("DialogRef")
        // Control Manager types
        .allowlist_type("ControlRecord")
        .allowlist_type("ControlRef")
        .allowlist_type("ControlHandle")
        .allowlist_type("ControlPartCode")
        .allowlist_type("ControlActionUPP")
        // TextEdit types
        .allowlist_type("TEHandle")
        .allowlist_type("TEPtr")
        .allowlist_type("TextStyle")
        .allowlist_type("TEStyleHandle")
        .allowlist_type("StScrpHandle")
        // Cursor types
        .allowlist_type("Cursor")
        .allowlist_type("CursPtr")
        .allowlist_type("CursHandle")
        // System environment types
        .allowlist_type("SysEnvRec")
        // Date/Time types
        .allowlist_type("DateTimeRec")
        // ========================================
        // Open Transport - Core Types
        // ========================================
        // References (opaque handles)
        .allowlist_type("ProviderRef")
        .allowlist_type("EndpointRef")
        .allowlist_type("MapperRef")
        .allowlist_type("OTConfigurationRef")
        .allowlist_type("OTClientContextPtr")
        // Flags and codes
        .allowlist_type("OTOpenFlags")
        .allowlist_type("OTFlags")
        .allowlist_type("OTResult")
        .allowlist_type("OTEventCode")
        .allowlist_type("OTNotifyProcPtr")
        .allowlist_type("OTNotifyUPP")
        // Basic types
        .allowlist_type("OTAddressType")
        .allowlist_type("OTByteCount")
        .allowlist_type("OTTimeout")
        .allowlist_type("OTSequence")
        .allowlist_type("OTBand")
        // Buffer and data structures
        .allowlist_type("TNetbuf")
        .allowlist_type("strbuf")
        .allowlist_type("OTData")
        // XTI structures
        .allowlist_type("TBind")
        .allowlist_type("TCall")
        .allowlist_type("TDiscon")
        .allowlist_type("TUnitData")
        .allowlist_type("TUDErr")
        .allowlist_type("TOptMgmt")
        .allowlist_type("TOption")
        .allowlist_type("TEndpointInfo")
        .allowlist_type("OTAddress")
        // ========================================
        // Open Transport - TCP/IP Types
        // ========================================
        // Address types
        .allowlist_type("InetAddress")
        .allowlist_type("InetPort")
        .allowlist_type("InetHost")
        .allowlist_type("DNSAddress")
        .allowlist_type("InetDomainName")
        // DNS types
        .allowlist_type("InetSvcRef")
        .allowlist_type("InetHostInfo")
        .allowlist_type("InetSysInfo")
        .allowlist_type("InetMailExchange")
        .allowlist_type("DNSQueryInfo")
        // Interface info
        .allowlist_type("InetInterfaceInfo")
        // Skip layout tests for types that contain pointers because bindgen
        // runs on 64-bit host but target is 32-bit PowerPC (pointer size mismatch)
        .layout_tests(false)
        // Add derives for structs - Copy is needed for event handling and value passing
        .derive_copy(true)
        .derive_debug(true)
        .derive_partialeq(true)
        .derive_eq(true)
        .derive_default(true)
        .use_core()
        // Exclude RoutineRecord from PartialEq/Eq - it contains a function pointer
        // (procDescriptor: ProcPtr) which triggers unpredictable_function_pointer_comparisons
        // Note: no_partialeq also excludes Eq since Eq requires PartialEq
        .no_partialeq("RoutineRecord")
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
