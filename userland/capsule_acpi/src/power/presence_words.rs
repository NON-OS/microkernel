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

//! A battery put in or taken out, in words a person reads, said after the
//! counted line (`refresh::say_presence`). Pure: the host proofs mount it.

pub(crate) const PUT_IN: &[u8] = b"A battery was put in: its charge is read now";
pub(crate) const TAKEN_OUT: &[u8] =
    b"A battery was taken out: its charge is no longer counted or shown";

/// The words for a battery present `was`, and present `now`; None when
/// nothing changed.
pub(crate) fn presence_words(was: bool, now: bool) -> Option<&'static [u8]> {
    match (was, now) {
        (false, true) => Some(PUT_IN),
        (true, false) => Some(TAKEN_OUT),
        _ => None,
    }
}
