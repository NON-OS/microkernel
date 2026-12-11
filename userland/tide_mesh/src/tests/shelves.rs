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

//! A shelf keeps no more than its room and says so, drops a backup whose
//! frames are out of their place, and gives back nothing for a name it
//! does not keep.

use alloc::vec::Vec;

use super::backups::plain;
use super::fixtures::{bytes, paired, SHOWER, TYPER};
use crate::{ask, given, kept, lend, open_backup, seal_backup, MeshError, Pair, Seen, Shelf};
use crate::{CHUNK, KEEP_END};

/// The owner and the peer that keeps its backups, each with the way it
/// sees the other.
pub struct Ends<'a> {
    pub owner: (&'a mut Pair, Seen),
    pub peer: (&'a mut Pair, Seen),
}

impl Ends<'_> {
    /// Leaves `backup` with `shelf`: whether the peer says it keeps it.
    pub fn leave(
        &mut self,
        shelf: &mut Shelf,
        name: &[u8],
        backup: &[u8],
    ) -> Result<(), MeshError> {
        let mut answer = Vec::new();
        for frame in lend(self.owner.0, name, backup)? {
            answer = shelf.hear(self.peer.0, &self.peer.1, &frame)?;
        }
        kept(self.owner.0, &self.owner.1, &answer[0], backup)
    }

    /// What the peer gives back when asked for `name`.
    pub fn fetch(&mut self, shelf: &mut Shelf, name: &[u8]) -> Result<Vec<u8>, MeshError> {
        let frames = shelf.hear(self.peer.0, &self.peer.1, &ask(self.owner.0, name)?)?;
        let (mut gather, mut got) = (given(), None);
        for frame in &frames {
            got = gather.take(self.owner.0, &self.owner.1, frame)?;
        }
        got.ok_or(MeshError::Damaged)
    }
}

#[test]
fn a_shelf_keeps_no_more_than_its_room() {
    let (mut a, mut b) = paired(55);
    let key = bytes::<32>(55, 6);
    let mut ends = Ends { owner: (&mut a, TYPER), peer: (&mut b, SHOWER) };
    let mut shelf = Shelf::new(4 + 136);
    let home = seal_backup(&key, b"home", 1, &plain(100)).expect("seals");
    assert_eq!(ends.leave(&mut shelf, b"home", &home), Ok(()));
    let work = seal_backup(&key, b"work", 1, &plain(100)).expect("seals");
    assert_eq!(ends.leave(&mut shelf, b"work", &work), Err(MeshError::Full));
    assert_eq!((shelf.get(b"work"), shelf.held()), (None, 140));
    let later = seal_backup(&key, b"home", 2, &plain(100)).expect("seals");
    assert_eq!(ends.leave(&mut shelf, b"home", &later), Ok(()), "its own room again");
    let longer = seal_backup(&key, b"home", 3, &plain(101)).expect("seals");
    assert_eq!(ends.leave(&mut shelf, b"home", &longer), Err(MeshError::Full));
    assert_eq!(shelf.get(b"home"), Some(&later[..]));
    let back = ends.fetch(&mut shelf, b"home").expect("given back");
    assert_eq!(open_backup(&key, b"home", 0, &back), Ok((2, plain(100))));
}

#[test]
fn a_frame_out_of_its_place_keeps_nothing() {
    let (mut a, mut b) = paired(56);
    let key = bytes::<32>(56, 6);
    let mut shelf = Shelf::new(1 << 20);
    let backup = seal_backup(&key, b"home", 1, &plain(2 * CHUNK)).expect("seals");
    let mut ends = Ends { owner: (&mut a, TYPER), peer: (&mut b, SHOWER) };
    let absent = ends.fetch(&mut shelf, b"home").expect("an empty answer");
    assert_eq!(open_backup(&key, b"home", 0, &absent), Err(MeshError::Absent));
    let part = a.seal(crate::KEEP, &[4, b'h', b'o', b'm', b'e']).expect("seals");
    assert_eq!(shelf.hear(&mut b, &SHOWER, &part).map(|f| f.len()), Ok(0));
    let asked = ask(&mut a, b"home").expect("asks");
    assert_eq!(shelf.hear(&mut b, &SHOWER, &asked), Err(MeshError::Damaged));
    assert_eq!((shelf.get(b"home"), shelf.held()), (None, 0));
    let whole = a.seal(KEEP_END, &[4, b'w', b'o', b'r', b'k', 9]).expect("seals");
    assert!(shelf.hear(&mut b, &SHOWER, &whole).is_ok());
    assert_eq!((shelf.get(b"work"), shelf.held()), (Some(&[9u8][..]), 5));
    for body in [&[0u8, 1, 2][..], &[5, b'h', b'o'][..], &[65; 70][..], &[][..]] {
        let (mut a, mut b) = paired(57);
        let frame = a.seal(KEEP_END, body).expect("seals");
        assert_eq!(Shelf::new(1 << 20).hear(&mut b, &SHOWER, &frame), Err(MeshError::Damaged));
    }
    let (mut a, mut b) = paired(58);
    let long = a.seal(crate::ASK, &[4, b'h', b'o', b'm', b'e', 0]).expect("seals");
    assert_eq!(shelf.hear(&mut b, &SHOWER, &long), Err(MeshError::Damaged));
    let frames = lend(&mut a, b"home", &backup).expect("lends");
    let mut answer = Vec::new();
    for frame in &frames {
        answer = shelf.hear(&mut b, &SHOWER, frame).expect("kept");
    }
    let mut other = backup.clone();
    other[40] ^= 1;
    assert_eq!(kept(&mut a, &TYPER, &answer[0], &other), Err(MeshError::Damaged));
}
