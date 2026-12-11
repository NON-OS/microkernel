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

//! Reconciliation over two stores the input fills from a pool of signed
//! records (three publishers, eight apps, seqs 1 to 3, listings and
//! tombstones). Whatever each applied, the two end with the same set, and
//! a second pass sends nothing.

#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use world_record::recon::{differing, needs, DEPTH, LEAF};
use world_record::store::Store;
use world_record::testing::Signer;

const NOW: u64 = 1_800_000_000_000;

fn pool() -> &'static Vec<Vec<u8>> {
    static P: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    P.get_or_init(|| {
        let mut out = Vec::new();
        for s in (1..=3).map(Signer::new) {
            for app in 0..8 {
                for seq in 1..=3 {
                    out.push(s.listing(&format!("app{app}"), seq, NOW + 3_600_000));
                    out.push(s.tombstone(&format!("app{app}"), seq, NOW + 3_600_000));
                }
            }
        }
        out
    })
}

fn reconcile(a: &mut Store, b: &mut Store) -> usize {
    let (mut sent, mut queue) = (0, vec![Vec::new()]);
    while let Some(p) = queue.pop() {
        for c in differing(&a.summary(&p).unwrap(), &b.summary(&p).unwrap()) {
            let child = [p.clone(), vec![c]].concat();
            let (ea, eb) = (a.entries(&child).unwrap(), b.entries(&child).unwrap());
            if (ea.len() > LEAF || eb.len() > LEAF) && child.len() < DEPTH {
                queue.push(child);
                continue;
            }
            let (send, want) = needs(&ea, &eb);
            for id in &send {
                b.apply(a.get(id).unwrap().bytes.clone(), NOW).expect("a record b lacked");
            }
            for id in &want {
                a.apply(b.get(id).unwrap().bytes.clone(), NOW).expect("a record a lacked");
            }
            sent += send.len() + want.len();
        }
    }
    sent
}

fuzz_target!(|input: &[u8]| {
    let p = pool();
    let (mut a, mut b) = (Store::new(), Store::new());
    for x in input {
        let st = if x & 0x80 == 0 { &mut a } else { &mut b };
        let _ = st.apply(p[(*x & 0x7F) as usize % p.len()].clone(), NOW);
    }
    reconcile(&mut a, &mut b);
    assert_eq!(a.ranks(), b.ranks());
    assert_eq!(reconcile(&mut a, &mut b), 0);
});
