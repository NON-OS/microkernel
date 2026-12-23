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

//! Which spans of a guest hold code. A result a call writes for the guest
//! goes in by the kernel, which asks nothing of the page's protection, so
//! this capsule answers as Linux does: a page that may not be written is
//! EFAULT, and code stays the bytes that were proved.

use super::Region;

/// Whether any page of `[at, at + len)` may be run by the guest.
pub fn meets_code(regions: &[Region], at: u64, len: u64) -> bool {
    let end = at.saturating_add(len);
    regions.iter().any(|r| r.exec && r.at < end && at < r.at.saturating_add(r.len))
}
