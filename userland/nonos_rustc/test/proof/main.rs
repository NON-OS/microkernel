// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The host proof of userland/nonos_rustc: Rust std of the musl target on
//! the NONOS C library, linked with C++ on libc++ as rustc links LLVM. A
//! thread of std calls into C++, and std uses the file system and the
//! clock, so each reaches the kernel only through the C library.

use std::io::Write;

unsafe extern "C" {
    fn proof_cxx(n: i32) -> i32;
}

fn main() {
    let worker = std::thread::spawn(|| {
        // SAFETY: proof_cxx takes an int and returns an int; it holds no
        // pointer of the caller.
        unsafe { proof_cxx(21) }
    });
    let n = worker.join().unwrap_or(-1);
    let path = std::env::temp_dir().join("nonos-rustc-proof");
    let wrote = std::fs::File::create(&path).and_then(|mut f| f.write_all(b"proof"));
    let read = std::fs::read(&path).map(|b| b.len()).unwrap_or(0);
    let started = std::time::Instant::now();
    println!(
        "cxx {n} file {} read {read} clock {}",
        wrote.is_ok(),
        started.elapsed().as_secs() < 60
    );
}
