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

//! Where an ET_DYN kernel is entered in its relocated image. Pure, so the
//! host proofs run this file.

/// How far past the image base the entry `entry` lies, when it lies inside
/// the span `[min_addr, max_addr)` the segments fill; None otherwise. The
/// loader allocates that span and nothing else, so an entry outside it
/// would jump into memory the kernel does not own.
pub fn dyn_entry_offset(entry: u64, min_addr: u64, max_addr: u64) -> Option<u64> {
    (entry >= min_addr && entry < max_addr).then(|| entry - min_addr)
}
