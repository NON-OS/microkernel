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

//! The UEFI manager: core struct, init, operations, security queries,
//! global state and variable access, with `UefiManager`, `UEFI_MANAGER`
//! and `is_initialized` re-exported.

pub mod core;
pub mod init;
pub mod ops;
pub mod security;
pub mod state;
pub mod variable;
pub mod variable_raw;

pub use core::UefiManager;
pub use state::{is_initialized, UEFI_MANAGER};
