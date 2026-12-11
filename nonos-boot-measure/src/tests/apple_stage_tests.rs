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

//! The Apple stage measurement: the same before and after the stage
//! relocates itself, a changed byte outside a slot changes it, a table that
//! is not whole RELATIVE entries inside the image is refused; and a
//! measurement handed over is held to the signed root and its slot.

use super::gate_build::{measurement, root, signed, TRAILER};
use super::record_build::verifier;
use crate::apple_stage::{apple_stage1, StageError};
use crate::gate::{self_reported_measurement, BootError};

const RELATIVE: u64 = 1027;

/// A 4 KiB image: bytes, then a table of `slots` RELATIVE entries at 0x800,
/// each slot in the last page.
fn stage(slots: &[usize]) -> (Vec<u8>, (usize, usize)) {
    let mut image: Vec<u8> = (0..4096u32).map(|i| (i * 7 + 3) as u8).collect();
    let start = 0x800;
    for (i, &at) in slots.iter().enumerate() {
        let e = start + 24 * i;
        image[e..e + 8].copy_from_slice(&(at as u64).to_le_bytes());
        image[e + 8..e + 16].copy_from_slice(&RELATIVE.to_le_bytes());
        image[e + 16..e + 24].copy_from_slice(&0x40u64.to_le_bytes());
    }
    (image, (start, start + 24 * slots.len()))
}

#[test]
fn relocating_the_stage_leaves_its_measurement() {
    let (file, rela) = stage(&[0xf00, 0xf10, 0xff8]);
    let mut running = file.clone();
    for at in [0xf00, 0xf10, 0xff8] {
        running[at..at + 8].copy_from_slice(&0x1_0005_8000_0040u64.to_le_bytes());
    }
    assert_eq!(apple_stage1(&file, rela), apple_stage1(&running, rela));
}

#[test]
fn a_byte_outside_a_slot_changes_it() {
    let (file, rela) = stage(&[0xf00]);
    for at in [0, 0x7ff, 0x810, 0xf08, 0xfff] {
        let mut changed = file.clone();
        changed[at] ^= 1;
        assert_ne!(apple_stage1(&file, rela), apple_stage1(&changed, rela), "{at:#x}");
    }
}

#[test]
fn a_table_that_does_not_hold_is_refused() {
    let (file, (s, e)) = stage(&[0xf00]);
    assert_eq!(apple_stage1(&file, (s, e + 1)), Err(StageError::Bounds));
    assert_eq!(apple_stage1(&file, (s, file.len() + 24)), Err(StageError::Bounds));
    for bad in [0xf04, 0x1000, 0x800] {
        let (image, rela) = stage(&[bad]);
        assert_eq!(apple_stage1(&image, rela), Err(StageError::Table), "{bad:#x}");
    }
    let (mut image, rela) = stage(&[0xf00]);
    image[0x808] = 2;
    assert_eq!(apple_stage1(&image, rela), Err(StageError::Table));
}

#[test]
fn a_measurement_handed_over_is_held_to_the_root_and_its_slot() {
    let a =
        self_reported_measurement(&measurement(), &signed(5), TRAILER, verifier).expect("admitted");
    assert_eq!((a.measurement, a.root, a.epoch), (measurement(), root(), 5));
    let mut other = measurement();
    other[0] ^= 1;
    let r = self_reported_measurement(&other, &signed(5), TRAILER, verifier);
    assert_eq!(r, Err(BootError::Path));
    let r = self_reported_measurement(&measurement(), &signed(5), TRAILER, |_, _, _| false);
    assert!(matches!(r, Err(BootError::Record(_))));
}
