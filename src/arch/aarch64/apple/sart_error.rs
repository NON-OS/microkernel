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

//! Why the SART (sart.rs) refused a range, or was refused whole.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SartError {
    /// The M5 `sart,coastguard`: no public layout, so nothing is written.
    Coastguard,
    /// A name with no layout here.
    Unknown,
    Empty,
    Unaligned,
    /// Past the end of the addresses, or of what the address register holds.
    Overflow,
    /// Longer than the length field of the layout.
    TooLong,
    /// Shares bytes with the range of this entry.
    Overlap(u8),
    Full,
    /// No entry of this kernel has exactly this range.
    NotOurs,
    /// An entry of this kernel no longer reads as it was written.
    Changed(u8),
    /// The entry did not take the write, and reads clear again.
    NotWritten(u8),
    /// The entry could not be cleared: its range may still be reached.
    Stuck(u8),
}
