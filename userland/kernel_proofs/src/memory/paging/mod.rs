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

// Page permission types resolve `crate::memory::paging::constants::*`.
pub mod constants;

pub mod types;

#[path = "../../../../../src/memory/paging/entry_store.rs"]
pub mod entry_store;
#[cfg(test)]
pub mod manager;
#[cfg(test)]
mod one_writer_tests;
#[path = "../../../../../src/memory/paging/table_book.rs"]
pub mod table_book;
#[cfg(test)]
mod table_book_tests;
#[path = "../../../../../src/memory/paging/table_copy.rs"]
pub mod table_copy;
#[cfg(test)]
mod table_copy_mem;
#[cfg(test)]
mod table_copy_tests;
#[path = "../../../../../src/memory/paging/table_grow.rs"]
pub mod table_grow;
#[cfg(test)]
mod table_grow_tests;
#[path = "../../../../../src/memory/paging/table_guard.rs"]
pub mod table_guard;
#[cfg(test)]
mod table_guard_glue_tests;
#[cfg(test)]
mod table_guard_tests;
#[cfg(test)]
mod table_sites_tests;
#[cfg(test)]
mod table_takeover_tests;
#[path = "../../../../../src/memory/paging/table_window.rs"]
pub mod table_window;
#[cfg(test)]
mod table_window_tests;
