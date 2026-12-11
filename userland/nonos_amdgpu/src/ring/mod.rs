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

//! The command ring the CP reads, and the PM4 type-3 packets written to it.

mod error;
mod frame;
pub mod opcode;
mod pm4;
mod pointers;

pub use error::{FrameError, Pm4Error, RingError};
pub use frame::{frames, Frame};
pub use pm4::{decode, encode, Header, BODY_MAX};
pub use pointers::{Ring, RING_MIN};
