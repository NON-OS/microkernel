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

//! Joining consensus entries to the microdescriptors they name.

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::directory::consensus::Entry;
use crate::directory::microdesc::Microdesc;
use crate::path::{Family, Ports, Relay, FAMILY_MAX};

/// Build the usable relay set from both halves, and the policy summaries of
/// the exits among them.
pub fn join(entries: &[Entry], found: &[([u8; 32], Microdesc)]) -> (Vec<Relay>, Ports) {
    let mut out = Vec::with_capacity(entries.len());
    let mut ports = Vec::new();
    let mut families = Families::default();
    for entry in entries {
        let Ok(at) = found.binary_search_by(|(d, _)| d.cmp(&entry.microdesc_digest)) else {
            continue;
        };
        let (_, micro) = &found[at];
        /*
         * More family IDs than a relay holds room for: it is left out, not
         * kept with a family missing, which would let it share a path with a
         * relay of the family that was dropped.
         */
        let Some(family) = families.of(&micro.family_ids) else {
            continue;
        };
        if entry.flags.exit {
            ports.push((entry.rsa_identity, micro.ports.clone()));
        }
        out.push(Relay {
            address: entry.address,
            or_port: entry.or_port,
            rsa_identity: entry.rsa_identity,
            ed25519_identity: micro.ed25519_identity,
            ntor_onion_key: micro.ntor_onion_key,
            flags: entry.flags,
            weight: entry.weight,
            exits_web: micro.exits_web,
            family,
        });
    }
    (out, Ports::new(ports))
}

/*
 * A consensus changes little from one hour to the next, and a relay's
 * microdescriptor changes less: Tor's own client keeps them and asks only for
 * the digests it does not hold. Dropping them all at each refresh refetched
 * every one every hour. Between the consensuses valid after 2026-11-27 17:00
 * and 18:00, 9,550 of 9,603 microdescriptors carried over and 53 were new:
 * one request at ninety two a time, where refetching them all took 105.
 */

/// Keep the microdescriptors `entries` still names, drop the rest, and move
/// the entries whose microdescriptor is not held to the front. Returns how
/// many those are: the prefix the batches are to ask for. Join order does not
/// matter, since a draw is by weight, not position.
pub fn carry_over(entries: &mut [Entry], micro: &mut Vec<([u8; 32], Microdesc)>) -> usize {
    let mut named: Vec<[u8; 32]> = entries.iter().map(|e| e.microdesc_digest).collect();
    named.sort_unstable();
    micro.retain(|(digest, _)| named.binary_search(digest).is_ok());
    let held = |e: &Entry| micro.binary_search_by(|(d, _)| d.cmp(&e.microdesc_digest)).is_ok();
    entries.sort_by_key(|e| held(e));
    entries.iter().take_while(|e| !held(e)).count()
}

/// Family IDs numbered in the order they are first met. The numbers mean
/// something only within the relay set one `join` builds.
#[derive(Default)]
struct Families {
    numbers: BTreeMap<[u8; 32], u32>,
}

impl Families {
    fn of(&mut self, ids: &[[u8; 32]]) -> Option<Family> {
        if ids.len() > FAMILY_MAX {
            return None;
        }
        let mut numbered = [0u32; FAMILY_MAX];
        for (slot, id) in numbered.iter_mut().zip(ids) {
            let next = self.numbers.len() as u32;
            *slot = *self.numbers.entry(*id).or_insert(next);
        }
        Family::of(&numbered[..ids.len()])
    }
}
