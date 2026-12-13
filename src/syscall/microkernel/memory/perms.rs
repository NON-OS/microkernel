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

//! The permissions of a user page from a protection, by the rule of
//! `page_bits.rs`.

use crate::memory::paging::PagePermissions;

use super::page_bits::page_bits;

/// Every page is present, so its frame stays with the mapping and is freed
/// with it; only the user bit says whether the program may touch it.
pub(super) fn page_permissions(prot: u32) -> PagePermissions {
    let bits = page_bits(prot);
    let mut perms = PagePermissions::READ;
    if bits.user {
        perms = perms | PagePermissions::USER;
    }
    if bits.write {
        perms = perms | PagePermissions::WRITE;
    }
    if bits.exec {
        perms = perms | PagePermissions::EXECUTE;
    }
    perms
}
