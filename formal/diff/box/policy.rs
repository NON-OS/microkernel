// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

//! A stand-in for nonos_linux_policy with the real mask bits and a `dests`
//! whose `check` accepts every list: the destination codec needs blake3 and
//! is not part of the F-16 model. gen.py names only valid destinations.

#![no_std]

#[path = "../../../userland/nonos_linux_policy/src/mask.rs"]
pub mod mask;

pub mod dests {
    pub const MAX_ENTRIES: usize = 64;

    pub fn check(list: &[u8]) -> Result<usize, ()> {
        Ok(list.len())
    }
}
