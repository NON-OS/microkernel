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

//! Log backends: the `LogBackend` trait, the RAM buffer backend, and the
//! serial backend in attack or capsule serial debug builds.

mod ram_buffer;
#[cfg(any(feature = "nonos-capsule-attack", feature = "capsule-serial-debug"))]
mod serial;
mod traits;

pub use ram_buffer::{RamBufferBackend, RAM_BUF_SIZE};
#[cfg(any(feature = "nonos-capsule-attack", feature = "capsule-serial-debug"))]
pub use serial::SerialBackend;
pub use traits::LogBackend;
