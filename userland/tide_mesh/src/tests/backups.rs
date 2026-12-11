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

//! Backups kept by each other over the pair come back whole. A sealed
//! backup cannot be read without the owner key, and no other backup
//! passes for it: a changed or missing byte, another name, an older turn
//! and another key are refused, and no two backups share a nonce.

use alloc::vec::Vec;

use super::fixtures::{bytes, paired, SHOWER, TYPER};
use super::shelves::Ends;
use crate::{open_backup, seal_backup, MeshError, Shelf, CHUNK, NAME};

pub fn plain(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 37 % 253) as u8).collect()
}

#[test]
fn the_peer_keeps_bytes_it_cannot_read() {
    let text = b"a line the peer must never see. ".repeat(40);
    let key = bytes::<32>(52, 6);
    let backup = seal_backup(&key, b"diary", 3, &text).expect("seals");
    assert!(text.windows(8).all(|w| !backup.windows(8).any(|s| s == w)));
    let other = bytes::<32>(52, 7);
    assert_eq!(open_backup(&other, b"diary", 0, &backup), Err(MeshError::Damaged));
    assert_eq!(open_backup(&key, b"diary", 0, &backup), Ok((3, text)));
}

#[test]
fn a_backup_changed_cut_renamed_or_older_is_refused() {
    let key = bytes::<32>(53, 6);
    let backup = seal_backup(&key, b"home", 5, &plain(200)).expect("seals");
    for at in [0, 7, 8, 19, 20, 120, backup.len() - 16, backup.len() - 1] {
        let mut changed = backup.clone();
        changed[at] ^= 1;
        assert_eq!(open_backup(&key, b"home", 0, &changed), Err(MeshError::Damaged), "byte {at}");
    }
    for len in [1, 8, 20, 35, backup.len() - 1] {
        assert_eq!(open_backup(&key, b"home", 0, &backup[..len]), Err(MeshError::Damaged));
    }
    assert_eq!(open_backup(&key, b"", 0, &[]), Err(MeshError::Absent));
    assert_eq!(open_backup(&key, b"hom", 0, &backup), Err(MeshError::Damaged));
    assert_eq!(open_backup(&key, b"homes", 0, &backup), Err(MeshError::Damaged));
    assert_eq!(open_backup(&key, b"home", 5, &backup), Ok((5, plain(200))));
    assert_eq!(open_backup(&key, b"home", 6, &backup), Err(MeshError::Stale));
    let mut moved = backup.clone();
    moved[..8].copy_from_slice(&6u64.to_le_bytes());
    assert_eq!(open_backup(&key, b"home", 6, &moved), Err(MeshError::Damaged));
}

#[test]
fn no_two_different_backups_share_a_nonce() {
    let key = bytes::<32>(54, 6);
    let seal = |key: &[u8; 32], name: &[u8], turn, text: &[u8]| {
        seal_backup(key, name, turn, text).expect("seals")
    };
    let first = seal(&key, b"home", 1, &plain(64));
    assert_eq!(first, seal(&key, b"home", 1, &plain(64)), "the same backup twice");
    let mut text = plain(64);
    text[0] ^= 1;
    let others = [
        seal(&key, b"home", 1, &text),
        seal(&key, b"homf", 1, &plain(64)),
        seal(&key, b"home", 2, &plain(64)),
        seal(&bytes::<32>(54, 7), b"home", 1, &plain(64)),
    ];
    for other in &others {
        assert_ne!(first[8..20], other[8..20]);
        assert_ne!(first[21..31], other[21..31], "a keystream used once");
    }
    let named = [b'n'; NAME];
    assert!(seal_backup(&key, &named, 1, b"x").is_ok());
    for name in [&named[..0], &[b'n'; NAME + 1][..]] {
        assert_eq!(seal_backup(&key, name, 1, b"x"), Err(MeshError::Damaged));
    }
}

#[test]
fn backups_kept_by_each_other_come_back_whole() {
    let (mut a, mut b) = paired(51);
    let (key_a, key_b) = (bytes::<32>(51, 6), bytes::<32>(51, 7));
    let (mut shelf_a, mut shelf_b) = (Shelf::new(1 << 20), Shelf::new(1 << 20));
    for (turn, len) in [0, 1, CHUNK - 30, CHUNK, 3 * CHUNK + 5].into_iter().enumerate() {
        let turn = turn as u64 + 1;
        let mine = seal_backup(&key_a, b"home", turn, &plain(len)).expect("seals");
        let theirs = seal_backup(&key_b, b"work", turn, &plain(len + 9)).expect("seals");
        let mut ends = Ends { owner: (&mut a, TYPER), peer: (&mut b, SHOWER) };
        assert_eq!(ends.leave(&mut shelf_b, b"home", &mine), Ok(()), "{len} bytes");
        let back = ends.fetch(&mut shelf_b, b"home").expect("given back");
        assert_eq!(open_backup(&key_a, b"home", turn, &back), Ok((turn, plain(len))));
        let mut ends = Ends { owner: (&mut b, SHOWER), peer: (&mut a, TYPER) };
        assert_eq!(ends.leave(&mut shelf_a, b"work", &theirs), Ok(()), "{len} bytes");
        let back = ends.fetch(&mut shelf_a, b"work").expect("given back");
        assert_eq!(open_backup(&key_b, b"work", turn, &back), Ok((turn, plain(len + 9))));
    }
    assert_eq!(shelf_b.held(), 4 + 8 + 12 + 3 * CHUNK + 5 + 16, "a later turn in place");
}
