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

use super::*;
use crate::changed::one_byte;
use crate::statement::{check, format_of, proof_of};
use crate::BootError;

#[test]
fn the_enrolled_loader_holds_under_its_gate() {
    assert_eq!(check(&loader(), TRAILER), Ok(()));
}

#[test]
fn the_statement_is_the_words_the_gate_proves() {
    let s = loader();
    assert_eq!(s.epoch, nonos_boot_measure::gate::BOOT_EPOCH);
    assert_eq!(s.words[8], 3, "the kind word of a loader");
    let k = Statement::new(Slot::Kernel, s.root, s.measurement).unwrap();
    assert_eq!(k.words[..8], s.words[..8]);
    assert_eq!(k.words[8], 0);
    assert_eq!(check(&k, TRAILER), Err(BootError::Trailer), "a loader trailer is no kernel's");
}

#[test]
fn one_byte_changed_in_the_proof_is_refused_by_the_stark() {
    let (copy, at) = one_byte(Slot::Loader, TRAILER).unwrap();
    let differ: Vec<usize> = (0..copy.len()).filter(|&i| copy[i] != TRAILER[i]).collect();
    assert_eq!(differ, [at]);
    let proof = proof_of(Slot::Loader, TRAILER).unwrap();
    assert!(at >= TRAILER.len() - proof.len());
    assert!(matches!(check(&loader(), &copy), Err(BootError::Proof(_))));
}

#[test]
fn another_measurement_or_root_is_refused() {
    let s = loader();
    let mut m = s.measurement;
    m[0] ^= 1;
    let other = Statement::new(Slot::Loader, s.root, m).unwrap();
    assert_eq!(check(&other, TRAILER), Err(BootError::Path));
    let mut root = s.root;
    root[1] ^= 1;
    if let Some(other) = Statement::new(Slot::Loader, root, s.measurement) {
        assert_eq!(check(&other, TRAILER), Err(BootError::Path));
    }
}

#[test]
fn the_format_is_read_from_the_proof() {
    assert_eq!(format_of(proof_of(Slot::Loader, TRAILER).unwrap()), Some(7));
    assert_eq!(format_of(PROOF8), Some(8));
    assert_eq!(format_of(b"none"), None);
}
