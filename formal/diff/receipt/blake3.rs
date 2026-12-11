// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

//! A stand-in for the blake3 crate with the calls chain.rs makes. It is not
//! BLAKE3: a 32-lane rolling sum over every byte given, which Run.lean
//! computes the same way, so the differential checks what chain.rs feeds
//! the hash and in which order, not the hash.

#![no_std]

extern crate alloc;

use alloc::vec::Vec;

pub struct Hasher(Vec<u8>);

pub struct Hash([u8; 32]);

impl Hasher {
    pub fn new() -> Hasher {
        Hasher(Vec::new())
    }

    pub fn update(&mut self, bytes: &[u8]) -> &mut Hasher {
        self.0.extend_from_slice(bytes);
        self
    }

    pub fn finalize(&self) -> Hash {
        let mut out = [0u8; 32];
        for (i, o) in out.iter_mut().enumerate() {
            let mut s = i as u64 + 1;
            for b in &self.0 {
                s = (s * 257 + u64::from(*b) + 1) % 1_000_003;
            }
            *o = (s % 256) as u8;
        }
        Hash(out)
    }
}

impl Hash {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}
