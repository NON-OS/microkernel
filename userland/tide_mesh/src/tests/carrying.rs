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

//! An image is carried in sealed parts and gathered whole on the other
//! machine; a part changed, dropped or out of its place ends the
//! carrying, and an image past the limit is not sent.

use alloc::vec;
use alloc::vec::Vec;

use super::fixtures::{paired, SHOWER, TYPER};
use crate::{carry, Gather, MeshError, CHUNK, LAST, MOST, PART};

fn image(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 31 % 251) as u8).collect()
}

#[test]
fn an_image_of_any_length_arrives_whole() {
    let (mut a, mut b) = paired(31);
    for len in [0, 1, CHUNK - 1, CHUNK, CHUNK + 1, 5 * CHUNK + 77] {
        let sent = image(len);
        let frames = carry(&mut a, &sent).expect("carries");
        assert_eq!(frames.len(), len.div_ceil(CHUNK).max(1), "{len} bytes");
        let mut gather = Gather::default();
        let mut got = None;
        for frame in &frames {
            assert!(got.is_none(), "only the last part ends it");
            got = gather.take(&mut b, &SHOWER, frame).expect("each part opens");
        }
        assert_eq!(got, Some(sent), "{len} bytes");
    }
    let back = carry(&mut b, b"and back").expect("carries");
    assert_eq!(Gather::default().take(&mut a, &TYPER, &back[0]), Ok(Some(b"and back".to_vec())));
}

#[test]
fn a_part_changed_dropped_or_out_of_place_ends_the_carrying() {
    let cut = |change: &dyn Fn(&mut Vec<Vec<u8>>)| {
        let (mut a, mut b) = paired(32);
        let mut frames = carry(&mut a, &image(3 * CHUNK)).expect("carries");
        change(&mut frames);
        let mut gather = Gather::default();
        frames.iter().map(|f| gather.take(&mut b, &SHOWER, f)).collect::<Vec<_>>()
    };
    let whole = cut(&|_| ());
    assert!(matches!(whole.as_slice(), [Ok(None), Ok(None), Ok(Some(_))]));
    let changed = cut(&|frames| frames[1][100] ^= 0x40);
    assert_eq!(changed[1..], [Err(MeshError::Damaged), Err(MeshError::Damaged)]);
    let dropped = cut(&|frames| drop(frames.remove(1)));
    assert_eq!(dropped, [Ok(None), Err(MeshError::Damaged)]);
    let swapped = cut(&|frames| frames.swap(0, 1));
    assert!(swapped.iter().all(|r| *r == Err(MeshError::Damaged)), "{swapped:?}");
    let twice = cut(&|frames| frames.insert(1, frames[0].clone()));
    assert_eq!(twice[1], Err(MeshError::Damaged));
}

#[test]
fn a_frame_that_is_no_part_is_no_image() {
    let (mut a, mut b) = paired(33);
    let other = a.seal(0x42, b"not a part").expect("seals");
    assert_eq!(Gather::default().take(&mut b, &SHOWER, &other), Err(MeshError::Damaged));
    assert_eq!((PART, LAST), (0x10, 0x11));
}

#[test]
fn an_image_past_the_limit_is_not_sent() {
    let (mut a, _) = paired(34);
    let long = vec![0u8; MOST + 1];
    assert_eq!(carry(&mut a, &long).err(), Some(MeshError::Damaged));
}
