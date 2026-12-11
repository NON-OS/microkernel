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

//! What the start form of a release finds, folded as the kernel folds it
//! (src/security/dev_roots/release.rs): the root a developer built for one
//! app at slot 0, and no root for a cap more or less, another image, or
//! another slot, so none of those can be enrolled under it.

use nonos_attest_path::{capsule_context, root_of_v5, slot_of, Kind};
use nonos_dev_root::{app_proof, EPOCH};

const RULE: &str = include_str!("../../../src/security/dev_roots/release_rule.rs");
/// The app slot and epoch of release_rule.rs, pinned to its text below.
const APP_SLOT: u8 = 0;
const RELEASE_EPOCH: u64 = 1;

fn m(byte: u8) -> [u8; 32] {
    *blake3::hash(&[byte; 64]).as_bytes()
}

/// The kernel fold of release.rs, restated from the pins below.
fn found(digest: &[u8; 32], caps: u64, trailer: &[u8]) -> Option<[u8; 32]> {
    let ctx = capsule_context(digest, caps, RELEASE_EPOCH);
    match (slot_of(trailer), root_of_v5(Kind::Capsule, &ctx, trailer)) {
        (Some(APP_SLOT), root) => root,
        _ => None,
    }
}

#[test]
fn the_kernel_finds_the_root_the_developer_built() {
    assert_eq!(RELEASE_EPOCH, EPOCH);
    assert!(RULE.contains("pub const APP_SLOT: u8 = 0;"));
    assert!(RULE.contains("pub const RELEASE_EPOCH: u64 = 1;"));
    let p = app_proof(&m(3), 0x59).unwrap();
    assert_eq!(found(&m(3), 0x59, &p.trailer), Some(p.root));
    let kernel = include_str!("../../../src/security/dev_roots/release.rs");
    assert!(kernel.contains("let ctx = capsule_context(digest, caps, RELEASE_EPOCH);"));
    assert!(kernel.contains("(slot_of(trailer), root_of_v5(Kind::Capsule, &ctx, trailer))"));
    assert!(kernel.contains("(Some(APP_SLOT), root) => root,"));
}

#[test]
fn a_cap_more_or_less_or_another_image_finds_another_root() {
    let p = app_proof(&m(3), 0x59).unwrap();
    for caps in [0x59 | 0x04, 0x19, 0x58, 0] {
        assert_ne!(found(&m(3), caps, &p.trailer), Some(p.root), "caps {caps:#x}");
    }
    assert_ne!(found(&m(4), 0x59, &p.trailer), Some(p.root));
}

#[test]
fn a_trailer_at_another_slot_finds_nothing() {
    let p = app_proof(&m(3), 0x59).unwrap();
    let mut moved = p.trailer.clone();
    *moved.last_mut().unwrap() = 1;
    assert_eq!(found(&m(3), 0x59, &moved), None);
    assert_eq!(found(&m(3), 0x59, &p.trailer[1..]), None, "malformed");
}
