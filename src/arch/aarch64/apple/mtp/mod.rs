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

//! MTP, the coprocessor in front of the keyboard and trackpad
//! (docs/apple/input.md).

mod described;
mod driver;
mod found;
mod heard;
mod pad;
mod run;
mod service;
mod sram;
mod state;
mod windows;

pub use super::mtp_state_words::{DRIVER_ENDED, DRIVER_UNREAD};
pub use described::{
    describe, describe_left_out, describe_refused, describe_sram, described, left_out,
};
pub use found::{say_found, say_refused};
pub use run::{unread, RELAY};
pub use service::step;
pub use state::keyboard_waits_for;
