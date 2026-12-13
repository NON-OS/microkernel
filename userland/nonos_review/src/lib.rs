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

//! NRV1: a review of one release of the Marketplace, written on a machine
//! that installed it, bound to that install receipt and signed with the
//! review key of that machine (abi/review.md). A record is read whole or
//! refused; nothing of a refused record is shown, stored or counted.

#![no_std]
#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]

extern crate alloc;

mod consts;
mod frame;
mod hidden;
mod read;
mod record;
mod refused;
mod sign;
mod tag;
mod words;

pub use consts::WRITTEN_BEFORE;
pub use consts::{HEAD_LEN, LISTING_MAX, MAGIC, MAX_LEN, SIGN_DOMAIN, SIG_LEN, TEXT_MAX, VERSION};
pub use frame::{frame, Frame};
pub use hidden::{COMBINING, REFUSED};
pub use read::read;
pub use record::Review;
pub use refused::Refused;
pub use sign::sign;
pub use tag::{id, tag};
pub use words::{listing_ok, text_ok, MARKS_MAX};
