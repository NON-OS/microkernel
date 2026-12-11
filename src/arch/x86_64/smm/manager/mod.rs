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

//! `SmmManager` and `SMM_MANAGER`: SMRAM region detection for Intel and
//! AMD, handler hashing, protection locking, SMI monitoring and integrity
//! checks.

mod detect;
mod detect_amd;
mod detect_intel;
mod handlers;
mod init;
mod monitor;
mod ops;
mod protection;
mod protection_amd;
mod protection_intel;
mod state;
mod verify;

pub use state::{SmmManager, SMM_MANAGER};
