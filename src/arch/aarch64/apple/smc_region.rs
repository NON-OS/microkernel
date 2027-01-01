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

//! Where in its region the shared buffer of an SMC that is only read may lie.
//! Pure.

use super::smc_types::{SHARED_PAGE, SHMEM_SIZE};

/// Whether the buffer at `at` leaves a whole page in the region, as macOS
/// holds it, and lies in one page, so mapping that page is enough.
pub fn in_its_page(at: u64, start: u64, len: u64) -> bool {
    let last = len.checked_sub(SHARED_PAGE).and_then(|room| start.checked_add(room));
    let in_page = at % SHARED_PAGE <= SHARED_PAGE - SHMEM_SIZE;
    at.is_multiple_of(8) && in_page && last.is_some_and(|last| (start..=last).contains(&at))
}
