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

//! Whether a removal waits to reach the disk (removed.rs), on lists laid
//! out as the kernel lays them (src/security/dev_roots/sealed_rule.rs,
//! held to it below): a root of the list on the disk missing from the list
//! offered waits; a root enrolled and removed again before any save does
//! not, since the disk never held it. Bytes out of shape never panic.

use super::removed::removal_waits;
use super::seen::{Guard, Seen};

const ENTRY_LEN: usize = 81;
const BODY_LEN: usize = 17 + 12 * ENTRY_LEN;

/// A sealed list of `roots`, the seal bytes zero: the shell never checks it.
fn list(roots: &[u8]) -> Vec<u8> {
    let mut l = vec![0u8; BODY_LEN + 32];
    l[..8].copy_from_slice(b"NDEVREL1");
    l[16] = roots.len() as u8;
    for (i, r) in roots.iter().enumerate() {
        l[17 + i * ENTRY_LEN..17 + i * ENTRY_LEN + 32].fill(*r);
    }
    l
}

#[test]
fn a_root_on_the_disk_missing_from_the_offer_waits() {
    let disk = Seen::List(list(&[0xA1, 0xB2]));
    assert!(removal_waits(&disk, &list(&[0xA1])), "the removal of B2 not seen");
    assert!(removal_waits(&disk, &list(&[0xB2, 0xC3])), "B2 kept, A1 removed, C3 added");
    assert!(removal_waits(&disk, &list(&[])), "every root removed");
    assert!(!removal_waits(&disk, &list(&[0xB2, 0xA1])), "the same roots in another order");
    assert!(!removal_waits(&disk, &list(&[0xA1, 0xB2, 0xC3])), "an enrol alone");
}

#[test]
fn a_root_the_disk_never_held_does_not_wait() {
    // Nothing on the disk: no root can come back.
    assert!(!removal_waits(&Seen::Nothing, &list(&[])));
    // C3 enrolled and removed this boot, never saved: the disk lacks it.
    assert!(!removal_waits(&Seen::List(list(&[0xA1])), &list(&[0xA1])));
}

#[test]
fn the_disk_moves_with_each_list_saved() {
    let mut guard = Guard::new(Seen::List(list(&[0xA1, 0xB2])));
    assert!(removal_waits(guard.on_disk(), &list(&[0xA1])));
    guard.landed(&list(&[0xA1]));
    assert!(!removal_waits(guard.on_disk(), &list(&[0xA1])), "a saved removal still waits");
    assert!(removal_waits(guard.on_disk(), &list(&[])));
}

#[test]
fn bytes_out_of_shape_never_panic() {
    let mut huge = list(&[0xA1]);
    huge[16] = 255;
    for disk in [vec![], vec![0u8; 16], vec![0xFF; 17], huge.clone(), huge[..100].to_vec()] {
        let _ = removal_waits(&Seen::List(disk.clone()), &huge);
        let _ = removal_waits(&Seen::List(huge.clone()), &disk);
    }
    // A count past the bytes reads the roots the bytes hold.
    assert!(removal_waits(&Seen::List(huge.clone()), &list(&[])));
}

#[test]
fn the_layout_is_that_of_the_kernel() {
    let kernel = include_str!("../../../../src/security/dev_roots/sealed_rule.rs");
    assert!(kernel.contains("pub const ENTRY_LEN: usize = 32 + 8 + 8 + 1 + APP_MAX;"));
    assert!(kernel.contains("const HEAD: usize = 8 + 8 + 1;"));
    assert!(kernel.contains("out[16] = entries.len() as u8;"));
    assert!(kernel.contains("e[..32].copy_from_slice(root);"));
    let rule = include_str!("../../../../src/security/dev_roots/release_rule.rs");
    assert!(rule.contains("pub const APP_MAX: usize = 32;"));
    let shell = include_str!("../../../capsule_desktop_shell/src/state/roots/removed.rs");
    assert!(shell.contains("const ENTRY_LEN: usize = 32 + 8 + 8 + 1 + 32;"));
    assert!(shell.contains("const HEAD: usize = 8 + 8 + 1;"));
    assert!(shell.contains("const COUNT_AT: usize = 16;"));
    assert_eq!(BODY_LEN + 32, 1021);
}
