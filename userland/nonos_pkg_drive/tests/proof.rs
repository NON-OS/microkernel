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

//! The file proof digest: fixed by path, serial, size and every byte, and
//! fed only in whole pieces from the first byte of the file.

use nonos_pkg_drive::proof::{FileProof, PIECE_BYTES};

fn d(path: &[u8], serial: u64, bytes: &[u8]) -> Option<[u8; 32]> {
    let mut p = FileProof::new(path, serial, bytes.len() as u64);
    for piece in bytes.chunks(PIECE_BYTES) {
        assert!(p.piece(piece));
    }
    p.done()
}

#[test]
fn every_input_moves_the_digest() {
    let bytes: Vec<u8> = (0..(PIECE_BYTES * 2 + 77)).map(|i| (i * 7) as u8).collect();
    let base = d(b"/pkg/bin/rustc", 3, &bytes).unwrap();
    assert_eq!(d(b"/pkg/bin/rustc", 3, &bytes).unwrap(), base);
    assert_ne!(d(b"/pkg/bin/rustd", 3, &bytes).unwrap(), base, "path");
    assert_ne!(d(b"/pkg/bin/rustc", 4, &bytes).unwrap(), base, "serial");
    let mut flipped = bytes.clone();
    flipped[PIECE_BYTES + 5] ^= 1;
    assert_ne!(d(b"/pkg/bin/rustc", 3, &flipped).unwrap(), base, "a flipped byte");
    assert_ne!(d(b"/pkg/bin/rustc", 3, &bytes[..bytes.len() - 1]).unwrap(), base, "size");
}

#[test]
fn a_piece_of_the_wrong_length_is_refused_and_an_unfinished_proof_has_no_digest() {
    let mut p = FileProof::new(b"/a", 1, PIECE_BYTES as u64 + 10);
    assert!(!p.piece(&[0u8; 10]), "a short first piece");
    assert!(p.piece(&vec![0u8; PIECE_BYTES]));
    assert!(!p.piece(&[0u8; 11]), "past the end");
    let mut q = FileProof::new(b"/a", 1, 20);
    assert!(q.piece(&[0u8; 20]));
    assert!(!q.piece(&[]), "nothing after the last piece");
    assert!(FileProof::new(b"/a", 1, PIECE_BYTES as u64 + 10).done().is_none());
    assert!(q.done().is_some());
}

#[test]
fn lengths_are_prefixed_so_no_split_of_the_fields_collides() {
    // "/ab" with serial s and "/a" whose serial bytes begin with b'b' would
    // collide if the fields were only joined.
    assert_ne!(d(b"/ab", 0, b"x"), d(b"/a", u64::from(b'b'), b"x"));
}
