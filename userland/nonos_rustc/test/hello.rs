// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The first program rustc-test builds: std output, a heap and a thread.

fn main() {
    let words: Vec<String> = ["hello", "from", "rustc"].iter().map(|w| w.to_string()).collect();
    let joined = std::thread::spawn(move || words.join(" ")).join();
    match joined {
        Ok(line) => println!("{line}"),
        Err(_) => std::process::exit(1),
    }
}
