//! aio_std: the async layer beside Rust's standard library. No `unsafe`.
//!
//! Checks: tasks and timers with the std idle wait (it lets std's threads
//! run); a `std::thread` waking a task through `sync::thread_channel` (the
//! time from the send to the task); `spawn_blocking` (on an MP task on Mac OS
//! 9, inline where there are no threads, as on a Macintosh Plus); the thread
//! pool (`pool::run` and `pool::map`) from 100 tasks at once; files
//! written by `aio::fs` read by `std::fs` and the other way round (same
//! default directory); an `aio::io::Error` as a `std::io::Error`; the
//! futures-io traits through `io::Compat`. Built with `AIO_NET=1`: `std::net`
//! and `aio::net` in one program, each used before and after the other (the
//! runner's host server at 10.0.2.2:47652).
//!
//! Writes `std-result.txt` and the marker `AIO-STD passed/checks PASS`.

#![forbid(unsafe_code)]

#[cfg(not(any(target_arch = "m68k", target_arch = "powerpc")))]
fn main() {}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
fn main() {
    program::main()
}

#[cfg(any(target_arch = "m68k", target_arch = "powerpc"))]
mod program {
    use std::cell::Cell;
    use std::fmt::Write as _;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use mac_toolbox_async::io::{self, AsyncReadExt, Compat};
    use mac_toolbox_async::sync::thread_channel;
    use mac_toolbox_async::time::sleep;
    use mac_toolbox_async::{block_on, fs, join, join_all, pool, runtime, spawn_blocking, spawn_local};

    struct Report {
        text: String,
        checks: u32,
        passed: u32,
    }

    impl Report {
        fn line(&mut self, s: &str) {
            println!("{s}");
            self.text.push_str(s);
            self.text.push('\r');
        }
        fn check(&mut self, ok: bool, name: &str, detail: String) {
            self.checks += 1;
            self.passed += ok as u32;
            self.line(&format!("{} {} {}", if ok { "PASS" } else { "FAIL" }, name, detail));
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    pub fn main() {
        mac_toolbox_core::init::init_all();
        let mut r = Report { text: String::new(), checks: 0, passed: 0 };
        let st = runtime::stats();
        r.line(&format!("aio_std: tm {} wne {} wake {}", st.time_manager as u8, st.wait_next_event as u8, st.wakes_process as u8));
        block_on(sleep(Duration::from_secs(2)));

        // Tasks and timers.
        let order = Rc::new(Cell::new(0u32));
        let t = Instant::now();
        let a = {
            let o = order.clone();
            spawn_local(async move {
                for _ in 0..5 {
                    sleep(ms(100)).await;
                    o.set(o.get() * 10 + 1);
                }
            })
        };
        let b = {
            let o = order.clone();
            spawn_local(async move {
                for _ in 0..3 {
                    sleep(ms(170)).await;
                    o.set(o.get() * 10 + 2);
                }
            })
        };
        let _ = block_on(join(a, b));
        let took = t.elapsed().as_millis();
        r.check(
            (500..=700).contains(&took) || runtime::stats().long_oversleeps > 0,
            "tickers",
            format!("order {} in {} ms (long oversleeps {})", order.get(), took, runtime::stats().long_oversleeps),
        );

        // A std::thread wakes a task.
        let (tx, mut rx) = thread_channel::<Instant>();
        let worker = std::thread::Builder::new().spawn(move || {
            std::thread::sleep(ms(200));
            tx.send(Instant::now());
        });
        match worker {
            Ok(h) => {
                let got = block_on(async { rx.recv().await.map(|sent| sent.elapsed()) });
                let _ = h.join();
                let lat = got.map(|d| d.as_micros() as u64);
                r.check(
                    matches!(lat, Some(us) if us <= 50_000),
                    "thread wakes task",
                    format!("{:?} us from the send to the task (bound 3 ticks)", lat),
                );
            }
            Err(e) => r.line(&format!("no threads here: {e} (thread check not run)")),
        }

        // spawn_blocking.
        let t = Instant::now();
        let got = block_on(spawn_blocking(|| {
            let on_main = mac_toolbox_core::main_thread::is_current();
            let mut x = 0u64;
            for i in 0..200_000u64 {
                x = x.wrapping_add(i * i);
            }
            (on_main, x)
        }));
        let threads = std::thread::Builder::new().spawn(|| ()).map(|h| h.join()).is_ok();
        r.check(
            matches!(got, Ok((on_main, x)) if on_main != threads && x == 2666646666700000),
            "spawn_blocking",
            format!(
                "{:?} in {} ms ({}, threads {})",
                got.as_ref().map(|g| g.0),
                t.elapsed().as_millis(),
                if matches!(got, Ok((false, _))) { "off the main thread" } else { "inline" },
                threads
            ),
        );

        // The thread pool: 100 tasks that each go there and back five times,
        // beside 100 closures of spawn_blocking and a map.
        let t = Instant::now();
        let trips: Vec<_> = (0..100u32)
            .map(|i| {
                spawn_local(async move {
                    let mut n = i;
                    for _ in 0..5 {
                        n = pool::run(move || n + 1).await;
                    }
                    n
                })
            })
            .collect();
        let waits: Vec<_> = (0..100u32).map(|i| spawn_blocking(move || i)).collect();
        let (trips, waits) = block_on(join(join_all(trips), join_all(waits)));
        let squares = block_on(pool::map(0..100u32, |i| i * i));
        r.check(
            trips.iter().enumerate().all(|(i, n)| *n == Ok(i as u32 + 5))
                && waits.iter().enumerate().all(|(i, n)| *n == Ok(i as u32))
                && squares.iter().enumerate().all(|(i, n)| *n == (i * i) as u32),
            "pool",
            format!("{} at once, 700 closures in {} ms", pool::threads(), t.elapsed().as_millis()),
        );

        // 30 closures of 10 ms, one after another where the threads are
        // cooperative: the other tasks get turns in between.
        let turns = Rc::new(Cell::new(0u32));
        let pulse = spawn_local({
            let turns = turns.clone();
            async move {
                loop {
                    sleep(Duration::from_millis(20)).await;
                    turns.set(turns.get() + 1);
                }
            }
        });
        let t = Instant::now();
        let spins = (0..30).map(|_| {
            pool::run(|| {
                let t = std::time::Instant::now();
                while t.elapsed() < std::time::Duration::from_millis(10) {}
            })
        });
        block_on(join_all(spins.collect::<Vec<_>>()));
        pulse.abort();
        r.check(turns.get() >= 3, "turns", format!("{} of the main thread's in {} ms", turns.get(), t.elapsed().as_millis()));

        // aio::fs and std::fs on the same files, named by the same
        // `std::path::Path`s (on Mac OS 9 in the runner the program is on a
        // locked CD: the files go to the volume `std-test`).
        let dir = if std::fs::metadata("/std-test").is_ok() { "/std-test/" } else { "" };
        let path = |n: &str| std::path::PathBuf::from(format!("{dir}{n}"));
        let (pa, pb, pc) = (path("AIO Std A"), path("AIO Std B"), path("AIO Std C"));
        let a_text = b"written by aio::fs\r".to_vec();
        let one = block_on(fs::write(&pa, &a_text)).map(|_| std::fs::read(&pa));
        let wrote_b = std::fs::write(&pb, b"written by std::fs\r");
        let two = block_on(fs::read(&pb));
        let meta = std::fs::metadata(&pa).map(|m| m.len());
        r.check(
            matches!(&one, Ok(Ok(v)) if *v == a_text)
                && wrote_b.is_ok()
                && matches!(&two, Ok(v) if v.as_slice() == b"written by std::fs\r")
                && meta.as_ref().ok() == Some(&19),
            "aio::fs + std::fs",
            format!(
                "{:?} {:?} {:?} {:?} ({})",
                one.as_ref().map(|x| x.as_ref().map(|v| v.len())),
                wrote_b,
                two.as_ref().map(|v| v.len()),
                meta,
                pa.display()
            ),
        );
        let _ = std::fs::remove_file(&pa);
        let _ = std::fs::remove_file(&pb);

        // Errors.
        let nf = block_on(fs::metadata(&path("AIO Std none"))).err();
        let as_std: Option<std::io::Error> = nf.map(std::io::Error::from);
        r.check(
            as_std.as_ref().map(|e| e.kind()) == Some(std::io::ErrorKind::NotFound),
            "io::Error -> std::io::Error",
            format!("{:?}", as_std),
        );

        // futures-io through Compat.
        let compat = block_on(async {
            fs::write(&pc, b"compat").await?;
            let f = fs::File::open_read(&pc).await?;
            let mut c = Compat::new(f);
            let mut v = Vec::new();
            futures_read_to_end(&mut c, &mut v).await?;
            let _ = fs::remove_file(&pc).await;
            Ok::<_, std::io::Error>(v)
        });
        r.check(matches!(&compat, Ok(v) if v.as_slice() == b"compat"), "futures-io Compat", format!("{:?}", compat.as_ref().map(|v| v.len())));

        if option_env!("AIO_NET").is_some() {
            net(&mut r);
        }

        let st = runtime::stats();
        r.check(
            st.io.in_flight == 0 && st.slots == 0 && st.timers == 0,
            "counters",
            format!(
                "issued {} completed {} passes {} waits {} oversleep max {}t long {}",
                st.io.issued, st.io.completed, st.passes, st.waits, st.max_oversleep, st.long_oversleeps
            ),
        );
        let verdict = if r.passed == r.checks { "PASS" } else { "FAIL" };
        let tail = format!("AIO-STD {}/{} {}", r.passed, r.checks, verdict);
        r.text.push_str(&tail);
        r.text.push('\r');
        // `sync_all` (fsync: the file, then its volume): a new file's catalog
        // entry stays in the File Manager's cache otherwise, and a machine
        // switched off (or an emulator stopped at the marker) loses it.
        if let Ok(mut f) = std::fs::File::create(format!("{dir}std-result.txt")) {
            use std::io::Write as _;
            let _ = f.write_all(r.text.as_bytes()).and_then(|_| f.sync_all());
        }
        let mut line = String::new();
        let _ = write!(line, "{tail}");
        println!("{line}");
        std::thread::sleep(ms(1000));
    }

    /// `futures_io::AsyncRead` driven by hand (no futures-util here).
    async fn futures_read_to_end<R: futures_io::AsyncRead + Unpin>(r: &mut R, v: &mut Vec<u8>) -> std::io::Result<usize> {
        let mut buf = [0u8; 64];
        let mut total = 0;
        loop {
            let n = std::future::poll_fn(|cx| std::pin::Pin::new(&mut *r).poll_read(cx, &mut buf)).await?;
            if n == 0 {
                return Ok(total);
            }
            v.extend_from_slice(&buf[..n]);
            total += n;
        }
    }

    fn std_round_trip() -> std::io::Result<Vec<u8>> {
        use std::io::{Read, Write};
        // As net_window does: a SocketAddr and one stream. A version with a
        // `&str` address, `try_clone` and a BufReader failed with
        // InvalidInput after connecting (the server saw the connections),
        // most likely in `try_clone`; not looked into further.
        let addr: std::net::SocketAddr = ([10, 0, 2, 2], 47652).into();
        let mut s = std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(10))?;
        s.set_read_timeout(Some(Duration::from_secs(10)))?;
        fn line(s: &mut std::net::TcpStream) -> std::io::Result<Vec<u8>> {
            let mut v = Vec::new();
            let mut b = [0u8; 1];
            while v.last() != Some(&b'\n') {
                if s.read(&mut b)? == 0 {
                    break;
                }
                v.push(b[0]);
            }
            Ok(v)
        }
        line(&mut s)?;
        s.write_all(b"std\r\n")?;
        line(&mut s)
    }

    async fn aio_round_trip() -> io::Result<Vec<u8>> {
        let mut s = mac_toolbox_async::net::TcpStream::connect("10.0.2.2:47652").await?;
        let mut g = Vec::new();
        s.read_until(b'\n', &mut g).await?;
        s.write_all(b"aio\r\n").await?;
        let mut e = Vec::new();
        s.read_until(b'\n', &mut e).await?;
        Ok(e)
    }

    fn net(r: &mut Report) {
        let s1 = std_round_trip();
        let a1 = block_on(mac_toolbox_async::time::timeout(Duration::from_secs(15), aio_round_trip()));
        let s2 = std_round_trip();
        let a2 = block_on(mac_toolbox_async::time::timeout(Duration::from_secs(15), aio_round_trip()));
        let ok_s = |x: &std::io::Result<Vec<u8>>| matches!(x, Ok(v) if v.as_slice() == b"std\r\n");
        let ok_a = |x: &Result<io::Result<Vec<u8>>, mac_toolbox_async::time::Elapsed>| matches!(x, Ok(Ok(v)) if v.as_slice() == b"aio\r\n");
        r.check(
            ok_s(&s1) && ok_a(&a1) && ok_s(&s2) && ok_a(&a2),
            "std::net + aio::net",
            format!(
                "std {:?} aio {:?} std {:?} aio {:?} (stack {:?})",
                s1.as_ref().map(|v| v.len()).map_err(|e| e.kind()),
                a1.as_ref().map(|x| x.as_ref().map(|v| v.len())),
                s2.as_ref().map(|v| v.len()).map_err(|e| e.kind()),
                a2.as_ref().map(|x| x.as_ref().map(|v| v.len())),
                mac_toolbox_async::net::stack()
            ),
        );
    }
}
