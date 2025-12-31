//! Simple HTTP download example based on "Networking With Open Transport" book
//!
//! This is a minimal test to verify the networking stack works.
//! It connects to a web server and downloads a simple page.
//!
//! Beep patterns:
//! - 1 beep: Started
//! - 2 beeps: OT initialized
//! - 3 beeps: Download succeeded
//! - Long beep + N short: Error (N = error code mod 10)

#![no_std]
#![no_main]

use mac_toolbox_core::net::OpenTransport;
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
    // 1 beep: we reached main()
    sys_beep(10);
    delay(30);

    // Initialize Open Transport
    let _ot = match OpenTransport::init() {
        Ok(ot) => {
            // 2 beeps: OT initialized
            sys_beep(10);
            delay(20);
            sys_beep(10);
            delay(30);
            ot
        }
        Err(_) => {
            // Long beep: OT init failed
            sys_beep(120);
            return;
        }
    };

    // Run the download test
    match download_simple() {
        Ok(()) => {
            // 3 beeps: success
            sys_beep(10);
            delay(20);
            sys_beep(10);
            delay(20);
            sys_beep(10);
        }
        Err(code) => {
            // Long beep + error code beeps
            sys_beep(60);
            delay(30);
            let beeps = if code < 0 {
                (-code % 10) as u32
            } else {
                (code % 10) as u32
            };
            for _ in 0..beeps {
                sys_beep(10);
                delay(20);
            }
        }
    }
}

fn download_simple() -> Result<(), i32> {
    // Open TCP endpoint
    let config = unsafe { sys::OTCreateConfiguration(b"tcp\0".as_ptr() as *const i8) };
    if config.is_null() {
        return Err(-1);
    }

    let mut err = 0i32;
    let ep = unsafe { sys::OTOpenEndpoint(config, 0, core::ptr::null_mut(), &mut err) };
    if ep.is_null() || err != 0 {
        return Err(err);
    }

    // Set synchronous and blocking mode
    unsafe {
        sys::OTSetSynchronous(ep);
        sys::OTSetBlocking(ep);
    }

    // Bind to any local address
    err = unsafe { sys::OTBind(ep, core::ptr::null_mut(), core::ptr::null_mut()) };
    if err != 0 {
        unsafe { sys::OTCloseProvider(ep) };
        return Err(err);
    }

    // Create TCall for connection (10.0.2.2:8080 - host in SheepShaver/QEMU)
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
            unsafe { sys::OTCloseProvider(ep) };
            return Err(-100); // Connection refused
        }
    }

    if err != 0 {
        unsafe { sys::OTCloseProvider(ep) };
        return Err(err);
    }

    // Send HTTP request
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
        unsafe { sys::OTCloseProvider(ep) };
        return Err(bytes_sent);
    }

    // Receive response
    let mut buffer = [0u8; TRANSFER_BUFFER_SIZE];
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
            // Data received, continue
        } else if bytes_received == K_OT_LOOK_ERR {
            let event = unsafe { sys::OTLook(ep) };
            match event {
                T_DISCONNECT => {
                    unsafe { sys::OTRcvDisconnect(ep, core::ptr::null_mut()) };
                    break;
                }
                T_ORDREL => {
                    unsafe { sys::OTRcvOrderlyDisconnect(ep) };
                    let _ = unsafe { sys::OTSndOrderlyDisconnect(ep) };
                    break;
                }
                _ => break,
            }
        } else if bytes_received == K_OT_NO_DATA_ERR {
            delay(1);
        } else {
            break;
        }
    }

    unsafe { sys::OTCloseProvider(ep) };

    Ok(())
}
