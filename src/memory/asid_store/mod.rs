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

//! Stores of bytes the caller chose into an address space that is not
//! running, through the directmap.
//!
//! The directmap is contiguous in physical terms, an address space is not:
//! two virtually adjacent pages are backed by unrelated frames. A store that
//! translates one address and then writes past the end of that address's
//! page writes into whichever frame physically follows, a page table among
//! them (NKA-2026-020). Every store here translates each 4 KiB page it
//! touches on its own and never lets one write leave the frame it was
//! translated to.

mod error;
mod frame_fill;
mod pieces;
mod store;
mod window;
mod word;

pub use error::StoreError;
pub use frame_fill::fill_frame;
pub use store::store_in_asid;
pub use word::store_word_in_asid;
