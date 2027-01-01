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

//! The driver as code: what the capsule binary runs, and what
//! apple_hid_proofs drives over a model of the relay, of a keyboard and of a
//! trackpad.

#![no_std]

extern crate alloc;

mod click;
mod count;
pub mod hid;
// The kernel's one definition of a record, by path.
#[path = "../../../src/arch/aarch64/apple/hid_record.rs"]
mod hid_record;
mod input;
mod interface;
mod interfaces;
mod keyboard;
mod layer;
mod mouse;
mod pad;
mod press;
mod read;
mod run;
mod say;
mod trackpad;
mod turn;
mod typing;

pub use run::run;

/// Where the mounted files of the I2C touchpad driver count a post refused.
mod state {
    pub use crate::count::Posts as State;
}

/// Where they say that input was dropped.
mod diag {
    pub use crate::say::line;
}

/// Where the mounted files of the USB keyboard driver find the layout of a
/// report.
mod descriptors {
    pub use nonos_hid_decode::report;
}
