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

//! Where one register access lands against the region it was asked of,
//! apart from the manager so a host test can run it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    Inside,
    Outside,
    Misaligned,
}

/// An access of `size` bytes (1, 2, 4 or 8) at `addr` against the region
/// `[base, base + len)`: inside only when every byte is in it and `addr`
/// is a multiple of `size`. An end that overflows is outside.
pub(crate) const fn fit(base: u64, len: u64, addr: u64, size: u64) -> Fit {
    let (Some(end), Some(top)) = (addr.checked_add(size), base.checked_add(len)) else {
        return Fit::Outside;
    };
    if addr < base || end > top {
        Fit::Outside
    } else if size == 0 || !addr.is_multiple_of(size) {
        Fit::Misaligned
    } else {
        Fit::Inside
    }
}
