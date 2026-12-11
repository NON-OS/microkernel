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
//! The developer root of one app admits exactly that program with exactly
//! the capabilities it was built for, folded with the gate own verify_v5,
//! and the kernel builds the same context and folds enrolled developer roots
//! the same way.

use nonos_attest_path::{capsule_context, verify_v5, Kind, LEN_V5, MAGIC_V5};
use nonos_dev_root::{app_proof, app_proof_of, EPOCH};

const LAYOUT: &str = include_str!("../../../src/security/capsule_attest/layout.rs");
const PATH: &str = include_str!("../../../src/security/capsule_attest/path.rs");
const ROOTS: &str = include_str!("../../../src/security/capsule_attest/against_root.rs");

fn m(byte: u8) -> [u8; 32] {
    *blake3::hash(&[byte; 64]).as_bytes()
}

fn admits(root: &[u8; 32], measurement: &[u8; 32], caps: u64, epoch: u64, t: &[u8]) -> bool {
    verify_v5(root, Kind::Capsule, &capsule_context(measurement, caps, epoch), t)
}

#[test]
fn the_root_admits_the_program_it_was_built_for() {
    let p = app_proof(&m(1), 0x59).unwrap();
    assert!(admits(&p.root, &m(1), 0x59, EPOCH, &p.trailer));
    assert_eq!(p.trailer.len(), LEN_V5);
    assert_eq!(&p.trailer[..8], &MAGIC_V5);
    assert_eq!(p.trailer.last(), Some(&0), "slot 0");
}

#[test]
fn another_image_other_caps_or_epoch_are_refused() {
    let p = app_proof(&m(1), 0x59).unwrap();
    let mut changed = m(1);
    changed[31] ^= 1;
    assert!(!admits(&p.root, &changed, 0x59, EPOCH, &p.trailer), "one bit of the image");
    assert!(!admits(&p.root, &m(1), 0x59 | 0x04, EPOCH, &p.trailer), "a capability more");
    assert!(!admits(&p.root, &m(1), 0x19, EPOCH, &p.trailer), "a capability less");
    assert!(!admits(&p.root, &m(1), 0x59, EPOCH + 1, &p.trailer), "another epoch");
}

#[test]
fn a_root_belongs_to_one_program_and_is_the_same_each_time() {
    let a = app_proof(&m(1), 0x59).unwrap();
    assert_eq!(a, app_proof(&m(1), 0x59).unwrap());
    assert_ne!(a.root, app_proof(&m(2), 0x59).unwrap().root);
    assert_ne!(a.root, app_proof(&m(1), 0x19).unwrap().root);
    let b = app_proof(&m(2), 0x59).unwrap();
    assert!(!admits(&a.root, &m(2), 0x59, EPOCH, &b.trailer), "one root, one program");
}

#[test]
fn padding_and_a_flipped_path_open_nothing() {
    let p = app_proof(&m(1), 0x59).unwrap();
    let ctx = capsule_context(&m(1), 0x59, EPOCH);
    assert!(!verify_v5(&p.root, Kind::Pad, &ctx, &p.trailer));
    let mut t = p.trailer.clone();
    t[20] ^= 1;
    assert!(!admits(&p.root, &m(1), 0x59, EPOCH, &t), "a sibling changed");
    let mut moved = p.trailer.clone();
    *moved.last_mut().unwrap() = 1;
    assert!(!admits(&p.root, &m(1), 0x59, EPOCH, &moved), "another slot");
}

#[test]
fn the_kernel_folds_enrolled_roots_with_this_context() {
    assert!(LAYOUT.contains("pub(crate) const POLICY_EPOCH: u64 = 1;"));
    assert_eq!(EPOCH, 1);
    assert!(PATH.contains("let ctx = capsule_context(digest, granted_caps, POLICY_EPOCH);"));
    assert!(PATH.contains("verify_v5(policy, Kind::Capsule, &ctx, trailer)"));
    assert!(ROOTS.contains("super::path::verify_against(trailer, digest, granted_caps, root)"));
}

#[test]
fn the_proof_of_an_image_is_the_proof_of_its_measurement() {
    let elf = b"\x7fELF the program nonos dev build wrote";
    let by_image = app_proof_of(elf, 0x59).unwrap();
    assert_eq!(by_image, app_proof(blake3::hash(elf).as_bytes(), 0x59).unwrap());
    assert!(admits(&by_image.root, blake3::hash(elf).as_bytes(), 0x59, EPOCH, &by_image.trailer));
}
