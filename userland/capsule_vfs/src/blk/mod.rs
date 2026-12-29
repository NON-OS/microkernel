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

mod client;
pub(crate) mod error;
pub mod load;
pub mod patience;
pub mod spent;
pub(crate) mod status;
pub mod store;
mod store_drop;
pub(crate) mod store_entry;
pub(crate) mod store_erase;
pub(crate) mod store_free;
mod store_header;
pub(crate) mod store_kept;
pub(crate) mod store_leftover;
pub(crate) mod store_patch;
pub(crate) mod store_remove;
pub(crate) mod store_replace;
mod store_room;
pub(crate) mod store_rules;
mod store_table;
mod store_toc;
pub(crate) mod store_withdraw;
pub(crate) mod store_write;
pub(crate) mod streamed;
mod wire;
