// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Whether the Platform Key is there, from how the firmware answered a read
//! of it (NKA-2026-048). A PK larger than the probe buffer answers
//! BUFFER_TOO_SMALL: it exists and is not empty, and was read as missing,
//! which turned a machine with a long PK into one with none. Present is all
//! the check can say; it does not verify the key. Pure, so the host proofs
//! hold it.

/// How the firmware answered the read of PK.
pub enum PkRead<'a> {
    /// The variable, whole.
    Read(&'a [u8]),
    /// There, and larger than the buffer offered.
    TooLarge,
    /// Any other answer: not found, or the read failed.
    Missing,
}

/// Whether a Platform Key is present: one read whole that is not all zero,
/// or one too large for the buffer.
pub fn present(read: PkRead<'_>) -> bool {
    match read {
        PkRead::Read(bytes) => bytes.iter().any(|&b| b != 0),
        PkRead::TooLarge => true,
        PkRead::Missing => false,
    }
}
