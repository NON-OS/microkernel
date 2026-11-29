// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Microdescriptors kept across a consensus refresh, and only the missing asked for.

use crate::batch::batch_count;
use crate::directory::consensus::Entry;
use crate::directory::microdesc::Microdesc;
use crate::manager::carry_over;
use alloc::vec::Vec;

fn entry(n: u16) -> Entry {
    let mut e =
        Entry { address: [10, (n >> 8) as u8, n as u8, 1], or_port: 9001, ..Entry::default() };
    e.rsa_identity = [1; 20];
    e.rsa_identity[..2].copy_from_slice(&n.to_be_bytes());
    e.microdesc_digest[..2].copy_from_slice(&n.to_be_bytes());
    e.microdesc_digest[31] = 1;
    e
}

fn held(ns: &[u16]) -> Vec<([u8; 32], Microdesc)> {
    let mut out: Vec<([u8; 32], Microdesc)> = ns
        .iter()
        .map(|n| {
            let md = Microdesc {
                ntor_onion_key: [3; 32],
                ed25519_identity: [4; 32],
                ..Microdesc::default()
            };
            (entry(*n).microdesc_digest, md)
        })
        .collect();
    out.sort_by_key(|(d, _)| *d);
    out
}

#[test]
fn a_cold_start_asks_for_every_entry() {
    let mut entries: Vec<Entry> = (0..200).map(entry).collect();
    let mut micro = Vec::new();
    let missing = carry_over(&mut entries, &mut micro);
    assert_eq!(missing, 200);
    assert_eq!(batch_count(&entries[..missing]), 3, "ninety two per request");
}

#[path = "carry_over_more_tests.rs"]
mod carry_over_more_tests;
