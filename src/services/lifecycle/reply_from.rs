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

//! Whose reply a kernel round trip takes (NKA-2026-142). The reply inbox is
//! those of the kernel, and a capsule can put bytes in it; the round trip matched a
//! reply by request id alone, so a capsule holding only IPC could answer the
//! kernel hash and signature checks with results over its own data. A
//! reply now counts only from the thread group of the capsule asked, as the
//! kernel stamped its sender; any other is dropped unread. Pure, so it is
//! checked on the host.

/// Whether a reply the thread group of whose sender is `from` answers a round
/// trip to the capsule whose group is `capsule`: never the kernel
/// stamp (0), and never another group.
pub(crate) const fn from_capsule(from: u32, capsule: u32) -> bool {
    from != 0 && from == capsule
}
