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

//! Removing NØNOS from a disk the installer wrote, so the machine starts
//! another system and the disk can be used again.
//!
//! Only a disk whose primary table is exactly the one this writer lays down,
//! the four NØNOS partitions and nothing else, is touched (`plan`): a disk
//! that holds another system, or shares one, is refused before any write.
//! Removal clears what makes the disk boot and open as NØNOS and leaves the
//! rest; it is not a secure wipe (`run`).

mod error;
mod plan;
mod run;

pub use error::RemoveError;
pub use plan::{removal, Removal};
pub use run::{remove, Removed};
