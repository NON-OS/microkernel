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

//! The SENDME body, against sendme_cell_encode, and the windows it pays
//! back, against or.h.

use crate::circuit::window::{
    circuit_sendme_boundary, CIRCUIT_INCREMENT, CIRCUIT_START, STREAM_INCREMENT, STREAM_START,
};
use crate::stream::sendme::body;

#[test]
fn the_body_is_version_one_then_the_digest() {
    let digest = [0xabu8; 20];
    let built = body(&digest);
    assert_eq!(built.len(), 23);
    assert_eq!(built[0], 1);
    assert_eq!(&built[1..3], &[0, 20]);
    assert_eq!(&built[3..], &digest[..]);
}

/// CIRCWINDOW_START 1000, CIRCWINDOW_INCREMENT 100, STREAMWINDOW_START 500,
/// STREAMWINDOW_INCREMENT 50: a window wider than a relay keeps is cells
/// it never sent being waited for, and the circuit stalls.
#[test]
fn the_windows_are_those_of_or_h() {
    assert_eq!((CIRCUIT_START, CIRCUIT_INCREMENT), (1000, 100));
    assert_eq!((STREAM_START, STREAM_INCREMENT), (500, 50));
}

#[test]
fn a_circuit_sendme_falls_due_on_every_hundredth_cell_only() {
    for n in [100, 200, 1000] {
        assert!(circuit_sendme_boundary(n), "{n}");
    }
    for n in [0, 1, 99, 101, 199, -100] {
        assert!(!circuit_sendme_boundary(n), "{n}");
    }
}
