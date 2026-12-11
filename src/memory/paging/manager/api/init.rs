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

//! Paging init and the `is_initialized` query, each taking the manager lock
//! with interrupts disabled.

use super::globals::PAGING_MANAGER;
use crate::arch::run_without_interrupts as without_interrupts;
use crate::memory::paging::error::PagingResult;
use crate::smp::lock_responsive;

pub fn init() -> PagingResult<()> {
    without_interrupts(|| lock_responsive(&PAGING_MANAGER).init())
}

pub fn is_initialized() -> bool {
    without_interrupts(|| lock_responsive(&PAGING_MANAGER).is_initialized())
}
