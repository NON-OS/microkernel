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

//! Each reason's number on the wire and its word in the marker.

use crate::availability_rule::Why;

#[test]
fn the_reasons_keep_their_wire_numbers() {
    let wire = [
        (Why::NetworkDown, 1),
        (Why::NoAuthority, 2),
        (Why::NoQuorum, 3),
        (Why::Outdated, 4),
        (Why::NoGuard, 5),
        (Why::Stale, 6),
        (Why::NoPath, 7),
    ];
    for (why, n) in wire {
        assert_eq!(why as u8, n);
    }
}

#[test]
fn each_reason_has_its_own_word() {
    let all = [
        Why::NetworkDown,
        Why::NoAuthority,
        Why::NoQuorum,
        Why::Outdated,
        Why::NoGuard,
        Why::Stale,
        Why::NoPath,
    ];
    for (i, a) in all.iter().enumerate() {
        assert!(!a.word().is_empty() && a.word().len() <= 23, "fits the marker");
        for b in &all[i + 1..] {
            assert_ne!(a.word(), b.word());
        }
    }
}
