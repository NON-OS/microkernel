// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A WASI preview 1 program that checks the runtime it runs under: its
//! arguments and only the environment it was given, files and directories
//! below the one preopened directory, and that no path or link reaches past
//! that directory. It prints one line per check and exits 0 only when all
//! hold.

#![feature(wasi_ext)]

use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::time::{SystemTime, UNIX_EPOCH};

fn check(name: &str, ok: bool, failed: &mut u32) {
    println!("{} {name}", if ok { "ok" } else { "FAIL" });
    *failed += u32::from(!ok);
}

fn main() {
    let mut failed = 0;
    let args: Vec<String> = std::env::args().collect();
    check("args", args.get(1).map(String::as_str) == Some("one") && args.len() == 3, &mut failed);
    let env: Vec<(String, String)> = std::env::vars().collect();
    check("env given, host's not", env == [("GIVEN".into(), "yes".into())], &mut failed);

    let mut f = fs::File::create("/work/a.txt").expect("create");
    f.write_all(b"hello, wasi").expect("write");
    f.seek(SeekFrom::Start(7)).expect("seek");
    let mut tail = String::new();
    fs::File::open("/work/a.txt").and_then(|mut r| r.read_to_string(&mut tail)).expect("read");
    check("write, seek and read", tail == "hello, wasi", &mut failed);
    check(
        "metadata",
        fs::metadata("/work/a.txt").map(|m| m.len() == 11 && m.is_file()).unwrap_or(false),
        &mut failed,
    );
    fs::create_dir("/work/sub").expect("mkdir");
    fs::rename("/work/a.txt", "/work/sub/b.txt").expect("rename");
    let names: Vec<String> = fs::read_dir("/work/sub")
        .expect("readdir")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .collect();
    check("rename and readdir", names == ["b.txt"], &mut failed);
    fs::remove_file("/work/sub/b.txt").expect("unlink");
    fs::remove_dir("/work/sub").expect("rmdir");
    check("unlink and rmdir", fs::metadata("/work/sub").is_err(), &mut failed);

    check("no .. past the directory", fs::read("/work/../outside.txt").is_err(), &mut failed);
    check("no path outside any directory", fs::read("/outside.txt").is_err(), &mut failed);
    let _ = std::os::wasi::fs::symlink_path("../outside.txt", "/work/up");
    check("no link past the directory", fs::read("/work/up").is_err(), &mut failed);
    check(
        "an inner link is followed",
        {
            fs::write("/work/in.txt", b"in").expect("write in");
            std::os::wasi::fs::symlink_path("in.txt", "/work/to-in").is_ok()
                && fs::read("/work/to-in").ok().as_deref() == Some(&b"in"[..])
        },
        &mut failed,
    );

    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    check("clock", now > 1_700_000_000, &mut failed);
    let t = std::time::Instant::now();
    std::thread::sleep(std::time::Duration::from_millis(20));
    check("sleep", t.elapsed().as_millis() >= 20, &mut failed);
    let (mut a, mut b) = ([0u8; 32], [0u8; 32]);
    check("random", random(&mut a) && random(&mut b) && a != b, &mut failed);
    std::process::exit(if failed == 0 { 0 } else { 1 });
}

#[link(wasm_import_module = "wasi_snapshot_preview1")]
extern "C" {
    fn random_get(buf: *mut u8, len: usize) -> u16;
}

fn random(buf: &mut [u8]) -> bool {
    // SAFETY: random_get writes exactly `len` bytes at `buf`, which is this
    // the memory of slice, and keeps no pointer to it.
    unsafe { random_get(buf.as_mut_ptr(), buf.len()) == 0 }
}
