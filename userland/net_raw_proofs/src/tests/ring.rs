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

//! The capture ring and its readers.

use crate::ring::{Ring, FRAMES};

#[test]
fn a_reader_takes_each_frame_once_and_hears_what_it_missed() {
    let mut r = Ring::default();
    let mut cur = r.head();
    assert_eq!(r.take(&mut cur), None);
    r.push(&[1]);
    r.push(&[2]);
    assert_eq!(r.take(&mut cur), Some((0, &[1u8][..])));
    assert_eq!(r.take(&mut cur), Some((0, &[2u8][..])));
    assert_eq!(r.take(&mut cur), None);
    for i in 0..(FRAMES as u32 + 10) {
        r.push(&i.to_le_bytes());
    }
    let (missed, f) = r.take(&mut cur).unwrap();
    assert_eq!(missed, 10, "lapped by ten");
    assert_eq!(f, &10u32.to_le_bytes());
    let mut late = r.head();
    r.push(&[9]);
    assert_eq!(r.take(&mut late), Some((0, &[9u8][..])), "a new reader starts at the head");
}
