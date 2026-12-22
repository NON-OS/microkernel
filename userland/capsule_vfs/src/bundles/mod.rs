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

//! `/toolchains`: the bundles of the tools partition (adr/0024), served
//! read only from the two kernel calls, each mounted with its parts on its
//! first lookup. Nothing here writes; the gate refuses every write under
//! `/toolchains` first (server/fs_gate/read_only.rs).

mod calls;
mod handle_read;
mod handles;
mod listing;
mod listing_pages;
mod mount;
mod refuse;
mod shelf;
mod spot;
mod start;
mod stat;
mod table_read;
mod tree;
mod walk;

pub use handles::is_bundle_fd;
pub use shelf::Shelf;
