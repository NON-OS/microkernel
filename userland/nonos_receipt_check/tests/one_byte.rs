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
//! The gate: every byte of an honest bundle, changed once, and where the
//! check fails for it. A byte a step reads fails at that step or earlier. A
//! byte of links 1 to 6 that no step reads (a commit id, a time, a count
//! no rule bounds) moves L6, so the challenge of the quote differs: that fails
//! at link 7 as "challenge", the name of the chain for it. The only bytes
//! that change nothing a signature or a step covers are the document
//! unbound ones: its capsule count, and TCG event data the firmware
//! measured something else for. Each of these still changes the receipt id.
//! After the first failure no step passes.

mod common;

use nonos_receipt::{split, split_attachments, Chain, Kind, Link};
use nonos_receipt_check::{check, Mode, Status};
use nsh_attest::Doc;

/// The step that reads each attachment kind.
fn step_of(kind: Kind) -> usize {
    match kind {
        Kind::TestFile => 1,
        Kind::Source => 2,
        Kind::Elf | Kind::Inference => 3,
        Kind::Proofs => 4,
        Kind::Trailer => 5,
        Kind::Events => 6,
    }
}

#[test]
fn every_changed_byte_fails_where_it_is_read_or_at_the_chain() {
    let b = common::bundle(4);
    let f = split(&b).unwrap();
    let base = b.as_ptr() as usize;
    let span = |s: &[u8]| (s.as_ptr() as usize - base, s.as_ptr() as usize - base + s.len());
    let links: Vec<(Link, (usize, usize))> =
        f.links.iter().map(|l| (l.link, (span(l.head).0, span(l.body).1))).collect();
    let attached: Vec<(Kind, (usize, usize))> = split_attachments(f.rest)
        .unwrap()
        .iter()
        .map(|a| (a.kind, (span(a.body).0 - 8, span(a.body).1)))
        .collect();
    let doc = Doc::parse(f.links[6].body).unwrap();
    let (log, quote_at) = (span(doc.log), span(f.links[6].body).0);
    let count = (quote_at + 108, quote_at + 112);
    let id = Chain::decode(&b).unwrap().id();
    let (mut at_step, mut at_chain, mut unbound) = (0, 0, 0);
    for i in 0..b.len() {
        let mut c = b.clone();
        c[i] ^= 0x01;
        let r = check(&c, Mode::Bundle);
        let first = r.steps.iter().position(|s| matches!(s.status, Status::Fail { .. }));
        let in_doc = (log.0..log.1).contains(&i) || (count.0..count.1).contains(&i);
        let Some(first) = first else {
            assert!(in_doc, "byte {i} changed and every step passed");
            assert_ne!(Chain::decode(&c).ok().map(|c| c.id()), Some(id), "byte {i}: same id");
            unbound += 1;
            continue;
        };
        assert!(r.steps[first + 1..].iter().all(|s| s.status == Status::NotReached), "byte {i}");
        let holder =
            links.iter().find(|(_, (s, e))| (*s..*e).contains(&i)).map(|(l, _)| l.kind() as usize);
        let reader =
            attached.iter().find(|(_, (s, e))| (*s..*e).contains(&i)).map(|(k, _)| step_of(*k));
        let limit = holder.or(reader).unwrap_or(1);
        let chain = matches!(r.steps[first].status, Status::Fail { field: "challenge", .. });
        match first < limit {
            true => at_step += 1,
            false => {
                assert!(
                    chain && first == 6,
                    "byte {i} in step {limit}'s bytes failed at {}",
                    first + 1
                );
                at_chain += 1;
            }
        }
    }
    assert_eq!(at_step + at_chain + unbound, b.len());
    println!(
        "{} bytes: {at_step} at their step, {at_chain} at the chain head, {unbound} unbound",
        b.len()
    );
}
