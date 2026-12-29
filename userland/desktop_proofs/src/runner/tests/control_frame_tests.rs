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

//! An app honours OP_PLACE_SELF only from the desktop shell and only in its
//! 24-byte form with a bounded rectangle; the frame the shell sends for a
//! scene line reads back as the rectangle it carries.

use super::super::control_frame::{decide, Ask, CONTROL_LEN, EDGE_MAX, PLACE_LEN};
use crate::shell_scene::frame::place_frame;
use crate::shell_scene::parse::Rect;

fn frame(op: u16, words: &[u32]) -> Vec<u8> {
    let mut f = b"NCTL".to_vec();
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&op.to_le_bytes());
    words.iter().for_each(|w| f.extend_from_slice(&w.to_le_bytes()));
    f
}

#[test]
fn the_shell_places_in_the_24_byte_form() {
    let place = frame(2, &[0, 28, 960, 1052]);
    assert_eq!(place.len(), PLACE_LEN);
    assert_eq!(decide(&place, || true), Ask::PlaceSelf(0, 28, 960, 1052));
    let edge = frame(2, &[EDGE_MAX, EDGE_MAX, EDGE_MAX, EDGE_MAX]);
    assert_eq!(decide(&edge, || true), Ask::PlaceSelf(EDGE_MAX, EDGE_MAX, EDGE_MAX, EDGE_MAX));
}

#[test]
fn focus_keeps_its_8_byte_form() {
    let focus = frame(1, &[]);
    assert_eq!(focus.len(), CONTROL_LEN);
    assert_eq!(decide(&focus, || true), Ask::FocusSelf);
    assert_eq!(decide(&frame(1, &[0, 0, 10, 10]), || true), Ask::Dropped);
}

#[test]
fn a_wrong_length_or_size_is_dropped() {
    assert_eq!(decide(&frame(2, &[]), || true), Ask::Dropped);
    assert_eq!(decide(&frame(2, &[0, 0, 10]), || true), Ask::NotControl);
    assert_eq!(decide(&frame(2, &[0, 0, 10, 10, 0]), || true), Ask::NotControl);
    assert_eq!(decide(&frame(2, &[0, 0, 0, 10]), || true), Ask::Dropped);
    assert_eq!(decide(&frame(2, &[0, 0, 10, 0]), || true), Ask::Dropped);
    assert_eq!(decide(&frame(2, &[EDGE_MAX + 1, 0, 10, 10]), || true), Ask::Dropped);
    assert_eq!(decide(&frame(2, &[0, 0, 10, EDGE_MAX + 1]), || true), Ask::Dropped);
    assert_eq!(decide(&frame(9, &[0, 0, 10, 10]), || true), Ask::Dropped);
    let mut other = frame(2, &[0, 0, 10, 10]);
    other[0] = b'X';
    assert_eq!(decide(&other, || true), Ask::NotControl);
}

#[test]
fn only_the_shell_is_honoured() {
    assert_eq!(decide(&frame(2, &[0, 28, 960, 1052]), || false), Ask::Dropped);
    assert_eq!(decide(&frame(1, &[]), || false), Ask::Dropped);
    let mut asked = false;
    assert_eq!(
        decide(b"not a control frame", || std::mem::replace(&mut asked, true)),
        Ask::NotControl
    );
    assert!(!asked, "the sender is looked up for a control frame alone");
}

#[test]
fn the_frame_of_the_shell_reads_back() {
    let rect = Rect { x: 12, y: 28, w: 960, h: 1052 };
    assert_eq!(decide(&place_frame(rect), || true), Ask::PlaceSelf(12, 28, 960, 1052));
}

#[test]
fn the_shell_snaps_in_the_12_byte_form_with_a_known_side() {
    use super::super::control_frame::SNAP_LEN;
    for side in 1..=4 {
        let snap = frame(3, &[side]);
        assert_eq!(snap.len(), SNAP_LEN);
        assert_eq!(decide(&snap, || true), Ask::SnapSelf(side));
        assert_eq!(decide(&snap, || false), Ask::Dropped, "only from the shell");
    }
    assert_eq!(decide(&frame(3, &[0]), || true), Ask::Dropped);
    assert_eq!(decide(&frame(3, &[5]), || true), Ask::Dropped);
    assert_eq!(decide(&frame(3, &[]), || true), Ask::Dropped, "the 8-byte form names no side");
    assert_eq!(decide(&frame(3, &[1, 2]), || true), Ask::NotControl);
    assert_eq!(decide(&frame(2, &[1]), || true), Ask::Dropped, "a place is never 12 bytes");
}

#[test]
fn the_snap_frame_of_the_shell_reads_back() {
    use crate::shell_snap_frame::snap_frame;
    for side in 1..=4 {
        assert_eq!(decide(&snap_frame(side), || true), Ask::SnapSelf(side));
    }
}
