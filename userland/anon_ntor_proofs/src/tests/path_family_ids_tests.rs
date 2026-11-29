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

//! Relay families from `family-ids`, on two live relays of one family.

use crate::directory::microdesc::{parse, pieces, Microdesc};
use crate::path::{Family, Relay};
use crate::sha256::digest as sha256;
use crate::tests::path_pool::relay;
use alloc::vec::Vec;

/*
 * Two relays of the consensus valid after 2026-11-27 18:00, both nicknamed
 * prsv: a Guard at 79.137.34.95 and an Exit at 147.90.234.34, two /16s, one
 * family (ed25519:cagGVCNHwlHnE5Ozbdqm4mCBatPwOHKl2tUBW8FelVs). Their entries
 * are copied from the consensus as served by gabelmoo, and their
 * microdescriptors as gabelmoo served them; each hashes to its `m` line. Of
 * 920 relays sampled from that consensus, 25 families spanned more than one
 * /16: 2,149 pairs the /16 rule alone would have let share a path.
 */
const ENTRIES: &str = include_str!("../../vectors/family-pair-entries.txt");
const MICRODESCS: &[u8] = include_bytes!("../../vectors/family-pair-microdescs.txt");
const FAMILY: &[u8] = b"ed25519:cagGVCNHwlHnE5Ozbdqm4mCBatPwOHKl2tUBW8FelVs";

fn microdescs() -> Vec<([u8; 32], Microdesc)> {
    let mut out: Vec<([u8; 32], Microdesc)> = pieces(MICRODESCS)
        .into_iter()
        .map(|(from, to)| {
            let body = &MICRODESCS[from..to];
            (sha256(body), parse(body).expect("a live microdescriptor parses"))
        })
        .collect();
    out.sort_by_key(|(digest, _)| *digest);
    out
}

fn with_family(address: [u8; 4], id: u8, ids: &[u32]) -> Relay {
    let mut out = relay(address, id);
    out.family = Family::of(ids).expect("within FAMILY_MAX");
    out
}

#[path = "path_family_ids_draw_tests.rs"]
mod path_family_ids_draw_tests;
#[path = "path_family_ids_entries.rs"]
mod path_family_ids_entries;
#[path = "path_family_ids_live_tests.rs"]
mod path_family_ids_live_tests;
#[path = "path_family_ids_room_tests.rs"]
mod path_family_ids_room_tests;
#[path = "path_family_ids_shared_tests.rs"]
mod path_family_ids_shared_tests;
