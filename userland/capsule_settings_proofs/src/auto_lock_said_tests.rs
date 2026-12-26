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

//! The auto-lock line says never for 0, the time the input router reads as
//! never locking, and the minutes for any other time.

use crate::auto_lock_said::auto_lock_said;

fn line(minutes: u8) -> Vec<u8> {
    let (before, n, after) = auto_lock_said(minutes);
    let mut out = before.to_vec();
    if let Some(n) = n {
        out.extend_from_slice(n.to_string().as_bytes());
    }
    out.extend_from_slice(after);
    out
}

#[test]
fn zero_is_never() {
    assert_eq!(line(0), b"auto-lock never");
}

#[test]
fn any_other_time_is_its_minutes() {
    assert_eq!(line(1), b"auto-lock after 1 min");
    assert_eq!(line(5), b"auto-lock after 5 min");
    assert_eq!(line(240), b"auto-lock after 240 min");
}

#[test]
fn only_zero_says_never() {
    for m in 1..=u8::MAX {
        assert!(!line(m).ends_with(b"never"), "{m}");
    }
}
