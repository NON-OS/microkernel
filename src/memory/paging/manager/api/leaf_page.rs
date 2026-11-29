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

//! A 4 KiB leaf entry as the frame it maps and the permissions it grants.

use crate::memory::addr::PhysAddr;
use crate::memory::paging::constants::{
    pte_address, pte_is_executable, pte_is_user, pte_is_writable,
};
use crate::memory::paging::types::PagePermissions;

/// The frame `entry` maps and what it grants.
pub(super) fn leaf_page(entry: u64) -> (PhysAddr, PagePermissions) {
    let mut perms = PagePermissions::READ;
    if pte_is_writable(entry) {
        perms = perms.insert(PagePermissions::WRITE);
    }
    if pte_is_executable(entry) {
        perms = perms.insert(PagePermissions::EXECUTE);
    }
    if pte_is_user(entry) {
        perms = perms.insert(PagePermissions::USER);
    }
    (PhysAddr::new(pte_address(entry)), perms)
}
