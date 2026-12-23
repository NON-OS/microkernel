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

//! The constants file of the kernel handoff and the flag names it
//! re-exports, mounted whole.

#[path = "../../../src/boot/handoff/types/constants.rs"]
pub mod constants;
#[path = "../../../src/boot/handoff/types/flag_names.rs"]
pub mod flag_names;
#[path = "../../../src/boot/handoff/types/setup.rs"]
pub mod setup;
pub use constants::flags;
