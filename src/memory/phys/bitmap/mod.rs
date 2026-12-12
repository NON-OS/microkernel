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

//! The frame bitmap: the `Bits` view, indexing, range set and clear, free
//! counts and contiguous run searches.

mod contiguous;
mod count;
mod index;
mod range;
mod view;
mod word_scan;

pub(super) use contiguous::{find_contiguous_free, find_contiguous_high};
pub(super) use count::{find_first_free, largest_free_run};
pub(super) use range::{clear_bit_range, is_range_allocated, set_bit_range, top_used};
pub(super) use view::Bits;
pub(super) use word_scan::{scan_high, Cursor, Scan};
