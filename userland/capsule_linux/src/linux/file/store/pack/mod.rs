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

//! Installed packages as packs (nonos_linux_pack): one store object a
//! package, its files served out of it. The pack of a package lives beside the
//! Linux trees, at `/linux-packs/<family>/<package>.pack` (paths.rs), with
//! the trailer this machine minted over its index beside it. A run serves
//! only its own family packs, and of them only its program closure
//! when the install kept one (closure.rs).

mod closure;
mod list;
mod load;
mod names;
mod page_read;
mod parted;
mod paths;
mod piece_join;
mod piece_pages;
mod pieces;
mod put;
mod refused;
mod running;
mod serve;
mod shelf;
mod store_shelf;
mod swap;
mod swap_head;
mod table;

pub use closure::{decode as decode_closure, encode as encode_closure, MAX_BYTES as CLOSURE_MAX};
pub use list::list;
pub use paths::{pack_path, trailer_of};
pub use put::{drop_parts, put, put_part, put_parts_record, remove};
pub use running::{run_closure, running};
pub use serve::{paged, read, read_pages, stat};
pub use shelf::Held;
pub use table::LOADS;
