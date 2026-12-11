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

//! The paging globals: `PAGING_MANAGER` behind a `TicketMutex` so mapping
//! CPUs take turns, and the `PAGING_STATS` counters.

use super::super::core::PagingManager;
use crate::memory::paging::stats::PagingStatistics;
use crate::smp::TicketMutex;

/// Taken in turn: a CPU mapping page by page takes it again the moment it
/// lets go, and with a plain spin lock it kept winning (smp/ticket.rs).
pub(crate) static PAGING_MANAGER: TicketMutex<PagingManager> =
    TicketMutex::new(PagingManager::new());
pub(crate) static PAGING_STATS: PagingStatistics = PagingStatistics::new();
