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

//! A firmware table the kernel would not load, in words a person reads,
//! said after the counted line (`tables.rs`). Pure: the host proofs mount
//! it.

/// "The firmware asked to load another of its tables (", the signature,
/// then `REFUSED_END`.
pub(crate) const REFUSED: &[u8] = b"The firmware asked to load another of its tables (";
pub(crate) const REFUSED_END: &[u8] =
    b") and the kernel refused it, so the devices that table describes are not used";
