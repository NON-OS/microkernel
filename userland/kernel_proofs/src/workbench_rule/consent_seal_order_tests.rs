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

//! The order of sealed lists pinned in the kernel source (sealed.rs,
//! seal_order.rs, latest.rs): no seal past a key that failed at restore,
//! the table and the generation read in one hold of the lock, and the list
//! kept only replaced by a newer one. The rule itself is proved on the host
//! (security/release_roots/seal_order_tests.rs).

use super::consent_sources::{code, HANDLER};

const SEALED: &str = include_str!("../../../../src/security/dev_roots/sealed.rs");
const LATEST: &str = include_str!("../../../../src/security/dev_roots/latest.rs");
const ORDER: &str = include_str!("../../../../src/security/dev_roots/seal_order.rs");

#[test]
fn every_seal_reads_the_table_and_its_generation_in_one_hold_of_the_lock() {
    let sealed = code(SEALED);
    let head = "pub fn sealed_list() -> Option<[u8; SEALED_LEN]> {";
    let body = &sealed[sealed.find(head).unwrap() + head.len()..];
    let first = "
    if !GATE.may_seal() {
        return None;
    }
    let snap = snapshot(&TABLE.lock(), &GENERATION);
    let body = encode(snap.generation, &snap.held[..snap.n])?;";
    assert!(body.starts_with(first), "a seal past a failed key, or a table read apart");
    assert!(body.contains("keep(out, snap.generation);"), "a list kept without its seal");
    assert_eq!(sealed.matches("TABLE").count(), 2, "the table read outside the snapshot");
    assert_eq!(sealed.matches("GENERATION").count(), 2, "a generation taken outside it");
    let order = code(ORDER);
    assert_eq!(order.matches("fetch_add(1, Ordering::SeqCst)").count(), 1);
    assert!(code(LATEST).contains("if replaces(latest.as_ref().map(|(_, g)| *g), generation) {"));
    // Only ops 11 and 13 seal, through `kept`.
    let h = code(HANDLER);
    assert_eq!(h.matches("sealed_list()").count(), 1);
    assert_eq!(h.matches("kept(out)").count(), 2);
    assert!(h.contains("Ok(_) => kept(out),") && h.contains("Some(_) => kept(out),"));
}
