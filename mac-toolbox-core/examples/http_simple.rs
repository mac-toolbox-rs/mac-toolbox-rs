//! Simple HTTP download example based on "Networking With Open Transport" book
//!
//! This is a minimal test to verify the networking stack works.
//! It connects to a web server and downloads a simple page.

#![no_std]
#![no_main]

use mac_toolbox_core::net::{Ipv4Addr, OpenTransport, SocketAddrV4};
use mac_toolbox_core::os::delay;
use mac_toolbox_core::sound::sys_beep;
use mac_toolbox_core::sys;
use mac_toolbox_macros::mac_main;

const TRANSFER_BUFFER_SIZE: usize = 4096;

// OT error codes
const K_OT_LOOK_ERR: i32 = -3158;
const K_OT_NO_DATA_ERR: i32 = -3162;

// OT event codes
const T_DISCONNECT: i32 = 0x0010;
const T_ORDREL: i32 = 0x0080;

#[mac_main]
fn main() {
    // Beep pattern: 1 beep = start, 2 beeps = OT init OK, 3 beeps = after drop, error = long beep

    // Single beep: we reached main()
    sys_beep(10);
    delay(60); // 1 second delay

    // Initialize Open Transport
    let _ot = match OpenTransport::init() {
        Ok(ot) => {
            // Two beeps: OT initialized successfully
            sys_beep(10);
            delay(30);
            sys_beep(10);
            delay(60);
            ot
        }
        Err(_) => {
            // Long beep: OT init failed
            sys_beep(120);
            delay(120);
            return;
        }
    };

    // Run the download test
    let result = download_simple();

    match result {
        Ok(()) => {
            // Success: three short beeps with longer gaps
            sys_beep(15);
            delay(45);
            sys_beep(15);
            delay(45);
            sys_beep(15);
            delay(60);
        }
        Err(code) => {
            // Error: long beep, then beep code times
            sys_beep(60);
            delay(60);
            let beeps = if code < 0 {
                (-code % 10) as u32
            } else {
                (code % 10) as u32
            };
            for _ in 0..beeps {
                sys_beep(10);
                delay(30);
            }
        }
    }

    // Distinctive pattern before OT drop: LONG-short-LONG (clearly recognizable)
    sys_beep(45);
    delay(30);
    sys_beep(10);
    delay(30);
    sys_beep(45);
    delay(60);

    // _ot drops here, calling CloseOpenTransport
    drop(_ot);

    // If we get here, OT closed successfully - 4 beeps with gaps
    sys_beep(15);
    delay(30);
    sys_beep(15);
    delay(30);
    sys_beep(15);
    delay(30);
    sys_beep(15);
    delay(60);
}

fn download_simple() -> Result<(), i32> {
    let mut err: i32;
    let mut ep: sys::EndpointRef = core::ptr::null_mut();
    let mut bound = false;

    // Open TCP endpoint
    let config = unsafe { sys::OTCreateConfiguration(b"tcp\0".as_ptr() as *const i8) };
    if config.is_null() {
        return Err(-1);
    }

    err = 0;
    ep = unsafe { sys::OTOpenEndpoint(config, 0, core::ptr::null_mut(), &mut err) };
    if ep.is_null() || err != 0 {
        return Err(err);
    }

    // Set synchronous and blocking mode
    unsafe {
        sys::OTSetSynchronous(ep);
        sys::OTSetBlocking(ep);
    }

    // Beep: endpoint opened
    sys_beep(5);
    delay(10);

    // Bind to any local address
    err = unsafe { sys::OTBind(ep, core::ptr::null_mut(), core::ptr::null_mut()) };
    if err != 0 {
        unsafe { sys::OTCloseProvider(ep) };
        return Err(err);
    }
    bound = true;

    // Beep: bound
    sys_beep(5);
    delay(10);

    // Set up connection to server
    // Using 10.0.2.2:8080 which is typically the host in SheepShaver/QEMU
    let _server_addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8080);

    // Create TCall for connection
    let mut inet_addr: sys::InetAddress = unsafe { core::mem::zeroed() };
    inet_addr.fAddressType = 2; // AF_INET
    inet_addr.fPort = 8080u16.to_be();
    inet_addr.fHost = u32::from_be_bytes([10, 0, 2, 2]);

    let mut snd_call: sys::TCall = unsafe { core::mem::zeroed() };
    snd_call.addr.buf = &mut inet_addr as *mut _ as *mut u8;
    snd_call.addr.len = core::mem::size_of::<sys::InetAddress>() as u32;

    // Connect
    err = unsafe { sys::OTConnect(ep, &mut snd_call, core::ptr::null_mut()) };

    if err == K_OT_LOOK_ERR {
        let event = unsafe { sys::OTLook(ep) };
        if event == T_DISCONNECT {
            if bound {
                unsafe { sys::OTUnbind(ep) };
            }
            unsafe { sys::OTCloseProvider(ep) };
            return Err(-100); // Connection refused
        }
    }

    if err != 0 {
        if bound {
            unsafe { sys::OTUnbind(ep) };
        }
        unsafe { sys::OTCloseProvider(ep) };
        return Err(err);
    }

    // Beep: connected!
    sys_beep(5);
    delay(10);
    sys_beep(5);
    delay(10);

    // Send a simple HTTP request
    let request = b"GET / HTTP/1.0\r\nHost: localhost\r\n\r\n";
    let bytes_sent = unsafe {
        sys::OTSnd(
            ep,
            request.as_ptr() as *mut core::ffi::c_void,
            request.len() as sys::OTByteCount,
            0,
        )
    };

    if bytes_sent < 0 {
        if bound {
            unsafe { sys::OTUnbind(ep) };
        }
        unsafe { sys::OTCloseProvider(ep) };
        return Err(bytes_sent);
    }

    // Beep: sent request
    sys_beep(5);
    delay(10);

    // Receive response
    let mut buffer = [0u8; TRANSFER_BUFFER_SIZE];
    let mut total_received: usize = 0;
    let mut flags: sys::OTFlags = 0;

    loop {
        let bytes_received = unsafe {
            sys::OTRcv(
                ep,
                buffer.as_mut_ptr() as *mut core::ffi::c_void,
                buffer.len() as sys::OTByteCount,
                &mut flags,
            )
        };

        if bytes_received > 0 {
            total_received += bytes_received as usize;
            // Short beep for each chunk received
            sys_beep(2);
        } else if bytes_received == K_OT_LOOK_ERR {
            let event = unsafe { sys::OTLook(ep) };
            match event {
                T_DISCONNECT => {
                    // Abortive disconnect
                    unsafe { sys::OTRcvDisconnect(ep, core::ptr::null_mut()) };
                    break;
                }
                T_ORDREL => {
                    // Orderly disconnect - receive it
                    unsafe { sys::OTRcvOrderlyDisconnect(ep) };
                    // Send our orderly disconnect
                    let _ = unsafe { sys::OTSndOrderlyDisconnect(ep) };
                    break;
                }
                _ => break,
            }
        } else if bytes_received == K_OT_NO_DATA_ERR {
            // No data available yet, wait a bit
            delay(1);
        } else {
            // Other error
            break;
        }
    }

    // Beep for each 1KB received (up to 5 beeps)
    delay(15);
    let kb_received = total_received / 1024;
    let beeps = if kb_received > 5 { 5 } else { kb_received };
    for _ in 0..beeps {
        sys_beep(5);
        delay(8);
    }

    // Cleanup - after a TCP connection, we should NOT call OTUnbind
    // The endpoint is no longer in a bound-but-idle state.
    // OTCloseProvider handles all cleanup for connected endpoints.

    // Beep before close
    sys_beep(10);
    delay(20);

    unsafe { sys::OTCloseProvider(ep) };

    // Beep after close
    sys_beep(10);
    delay(20);

    Ok(())
}
