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

//! A device a caller holds: found by driver, then read, written, flushed.

mod addressed;
mod capacity;
mod chunks;
mod discover;
mod geometry;
mod handle;
mod identity;
mod identity_parse;
mod io;
mod laid_out;
mod medium;
mod native;
mod no_name;
mod nvme;
mod present;
mod read;
mod refused;
mod span;
mod transfer;
mod units;
mod unserved;
mod wire;
mod wire_identity_parse;
mod write;

pub use discover::{discover, Found};
pub use geometry::Geometry;
pub use handle::BlockDevice;
pub use identity::Identity;
pub use present::controllers;
