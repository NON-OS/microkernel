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

//! The disk double: a sparse array of 512-byte sectors that records every
//! write and flush the volume sends, and rebuilds the disk a power cut at
//! any request would leave.

mod after_cut;
mod mix;
mod record;

pub use after_cut::{after_cut, Cut};
pub use mix::Mix;
pub use record::{
    dies_after, flush, install, read, sectors, sent, take, write, Disk, Event, Sector, SECTOR,
};
