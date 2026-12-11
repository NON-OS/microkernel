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
//! Every log error has its own words, so the person can tell them apart.

use nonos_eventlog::LogError::{self, *};

const ALL: [LogError; 13] = [
    Truncated,
    BadMagic,
    BadVersion,
    BadHeaderLen,
    TrailingBytes,
    TextTooLong,
    BodyTooLong,
    NotUtf8,
    SeqGap,
    TimeBackwards,
    SealMismatch,
    BadValue,
    Misplaced,
];

#[test]
fn every_error_says_something_of_its_own() {
    for (i, a) in ALL.iter().enumerate() {
        assert!(!a.says().is_empty());
        for b in &ALL[i + 1..] {
            assert_ne!(a.says(), b.says(), "{a:?} and {b:?}");
        }
    }
}
