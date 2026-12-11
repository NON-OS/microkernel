// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

//! Host harness over the box rules of capsule_linux, built unchanged:
//! boxed/preset.rs, items.rs, folders.rs and dests.rs, with policy.rs
//! standing for nonos_linux_policy. Each input line is a box word and a path
//! in hex, a tab between. It prints whether `folder` takes the path, then
//! the parsed box (preset, mask, folders, whether it names a destination)
//! and whether `may_write` lets the path be written, or `refused`.
//! Run.lean prints the same from the Lean model.

extern crate alloc;

#[path = "../../../userland/capsule_linux/src/linux/boxed"]
mod boxed {
    pub mod dests;
    pub mod folders;
    pub mod items;
    pub mod preset;
}

use boxed::folders::{folder, may_write};
use boxed::preset::{parse, Preset};
use std::io::BufRead;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

fn hex(v: &[u8]) -> String {
    v.iter().map(|b| format!("{:02x}", b)).collect()
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let (w, p) = line.split_once('\t').unwrap();
        let (word, path) = (unhex(w), unhex(p));
        let f = if folder(&path).is_ok() { "folder" } else { "nofolder" };
        let b = match parse(&word) {
            Err(_) => "refused".to_string(),
            Ok(b) => {
                let preset = match b.preset {
                    Preset::Strict => "strict",
                    Preset::Offline => "offline",
                    Preset::Allow => "allow",
                    Preset::Learn => "learn",
                };
                let fs: Vec<String> = b.folders.iter().map(|x| hex(x)).collect();
                let net = if b.dests.is_empty() { 0 } else { 1 };
                let wr = may_write(&b.folders, &path) as u8;
                format!("{} {} {} {} {}", preset, b.mask, fs.join(","), net, wr)
            }
        };
        println!("{} {}", f, b);
    }
}
