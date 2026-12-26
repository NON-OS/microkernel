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

//! The rule of one discovery pass, apart from the driver calls it makes.

/// What a look at candidate `idx` found: no driver registered under its
/// name, or a driver probed and its link up or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Absent,
    Probed { up: bool },
}

/// One pass over `count` candidates in order of preference from `start`,
/// probing at most `most` drivers: the first candidate whose link is up,
/// and where the next pass starts. A pass that binds starts the next one
/// at the top of the order again, so a candidate preferred to the bound
/// one is looked at on every pass and is taken the moment its link comes
/// up; one that ran out of probes resumes past the last probed; one that
/// found nothing starts again at the top.
pub fn sweep(
    count: usize,
    start: usize,
    most: usize,
    mut look: impl FnMut(usize) -> Look,
) -> (Option<usize>, usize) {
    let mut probes = 0usize;
    for step in 0..count {
        let idx = (start + step) % count;
        match look(idx) {
            Look::Absent => continue,
            Look::Probed { up: true } => return (Some(idx), 0),
            Look::Probed { up: false } => probes += 1,
        }
        if probes == most {
            return (None, (idx + 1) % count);
        }
    }
    (None, 0)
}
