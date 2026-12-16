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

//! The kernel reader of a package drive header held to the writer
//! layout (userland/nonos_pkg_drive/src/layout.rs, read as text here): the
//! signed span and both signature slots sit where the tool puts them, the
//! slots follow the signed bytes without overlap and fit in the header, and
//! a refused signature is told apart from every shape refusal.

const WRITER: &str = include_str!("../../../nonos_pkg_drive/src/layout.rs");

use super::header_rule::{
    Refused, ED25519_AT, ED25519_BYTES, HEADER_BYTES, MLDSA65_AT, MLDSA65_BYTES, SIGNED_BYTES,
};

#[test]
fn reader_offsets_are_the_writers() {
    let lines = [
        format!("pub const HEADER_BYTES: usize = {HEADER_BYTES};"),
        format!("pub const SIGNED_BYTES: usize = {SIGNED_BYTES};"),
        format!("pub const ED25519_AT: usize = {ED25519_AT};"),
        format!("pub const ED25519_BYTES: usize = {ED25519_BYTES};"),
        "pub const MLDSA65_AT: usize = ED25519_AT + ED25519_BYTES;".to_string(),
        format!("pub const MLDSA65_BYTES: usize = {MLDSA65_BYTES};"),
    ];
    for line in lines {
        assert!(WRITER.contains(&line), "writer layout lacks: {line}");
    }
}

#[test]
fn signature_slots_follow_the_signed_span_and_fit() {
    assert_eq!(ED25519_AT, SIGNED_BYTES);
    assert_eq!(MLDSA65_AT, ED25519_AT + ED25519_BYTES);
    const { assert!(MLDSA65_AT + MLDSA65_BYTES <= HEADER_BYTES) };
    assert_eq!(ED25519_BYTES, 64);
    assert_eq!(MLDSA65_BYTES, 3309);
}

#[test]
fn a_bad_signature_is_its_own_refusal() {
    let shape = [Refused::NotADrive, Refused::Version, Refused::Domain, Refused::Rollback];
    for r in shape {
        assert_ne!(r, Refused::Signature);
    }
}
