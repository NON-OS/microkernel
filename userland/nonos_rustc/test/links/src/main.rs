// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The probe of run.links, run in a child: what each path named reads as,
//! or EACCES, one line each, so the tool sees which links the child may use.

/// EACCES, by its number on Linux and NONOS alike: std reads EPERM as
/// the same kind.
const EACCES: i32 = 13;

fn main() {
    for path in std::env::args().skip(1) {
        match std::fs::read_to_string(&path) {
            Ok(text) => print!("{text}"),
            Err(e) if e.raw_os_error() == Some(EACCES) => println!("EACCES"),
            Err(e) => println!("{path}: {e}"),
        }
    }
}
