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

//! The permissions a reprotect installs on a page (reprotect_in_asid.rs):
//! the access bits the caller asks for, with the memory-type bits of the
//! present leaf and of the recorded mapping in place of any the caller
//! sent, so a register page never comes back as cached RAM and RAM never
//! gains a device type. The leaf is read too: a page mapped with no record
//! (or a record that says less) keeps the type it runs with.

use crate::memory::paging::types::PagePermissions;

const MEMORY_TYPE: PagePermissions =
    PagePermissions::NO_CACHE.union(PagePermissions::WRITE_THROUGH).union(PagePermissions::DEVICE);

/// `asked` with its memory-type bits replaced by those of `leaf` and of
/// `recorded` together; none where neither carries one.
pub(super) fn reprotect_bits(
    asked: PagePermissions,
    recorded: Option<PagePermissions>,
    leaf: PagePermissions,
) -> PagePermissions {
    let kept = (recorded.map_or(0, |r| r.bits()) | leaf.bits()) & MEMORY_TYPE.bits();
    asked.remove(MEMORY_TYPE).union(PagePermissions::from_bits(kept))
}
