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

//! `active_page_table_root`: the page-table root the paging hardware holds
//! now, read through `arch::paging::read_root` on every architecture.

// Reads through the paging hardware boundary, so every architecture that can
// name its page-table root reports the real one. Answering with a fixed value
// would hand callers an address that translates nothing.
pub(crate) fn active_page_table_root() -> u64 {
    crate::arch::paging::read_root()
}
