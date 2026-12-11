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

//! The hashes pinned. Each value was computed by a separate BLAKE3 (the
//! Python `blake3` package) over the layout section 3 of the ABI writes out,
//! so a change to the encoding or to a context string fails here.

use agent_graph::encode::graph_hash;
use agent_graph::hash::{file, hex, seal_root, tree, unhex};

use crate::fixture::{graph, shipping, TEST_ADD};

fn pinned(h: &str) -> [u8; 32] {
    unhex(h.as_bytes()).unwrap_or_else(|| panic!("not a hash: {h}"))
}

#[test]
fn the_seal_root_is_pinned() {
    let want = pinned("fea2cafe048973b8c6944ec7e979a3b52643613a9a796df8b3fadbfa6978d47a");
    assert_eq!(seal_root(&graph().seals), want);
}

#[test]
fn the_graph_hash_is_pinned() {
    let want = pinned("d60f007e5cc2ba557df4e62f8b8850f474e57401970ad5f723ea83b561484f96");
    assert_eq!(graph_hash(&graph()), want);
}

#[test]
fn the_tree_hash_is_pinned_and_ignores_order() {
    let src = file(b"def add(a, b):\n    return a + b\n");
    let a: [(&[u8], [u8; 32]); 2] =
        [(b"tests/sealed/test_add.py", file(TEST_ADD)), (b"src/adder/__init__.py", src)];
    let want = pinned("bfe57fd2975434477fcf95c97983e68d8411c27e886ae26d0cf88e2cb6e70ddb");
    assert_eq!(tree(&a), want);
    assert_eq!(tree(&[a[1], a[0]]), want);
    assert_ne!(tree(&a[..1]), want);
}

#[test]
fn the_first_link_is_pinned() {
    let want = pinned("3a7487f771e8dc09f8aae4e28544d5e626db13a33965eec675e3f852cee8ebda");
    assert_eq!(shipping(&graph())[0].link(), want);
}

#[test]
fn hex_round_trips_and_refuses_what_is_not_hex() {
    let h = file(b"x");
    assert_eq!(unhex(&hex(&h)), Some(h));
    assert_eq!(unhex(b"00"), None);
    assert_eq!(unhex(&[b'A'; 64]), None);
    assert_eq!(unhex(&[b'g'; 64]), None);
}
