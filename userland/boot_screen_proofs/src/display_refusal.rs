// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The refusal card and every advice table, the files of the loader itself. The
//! countdown that holds the card (hold.rs) reads the keyboard and stays out.

#[path = "../../../nonos-bootloader/src/display/boot/refusal/advice.rs"]
mod advice;

#[path = "../../../nonos-bootloader/src/display/boot/refusal/draw.rs"]
mod draw;

#[path = "../../../nonos-bootloader/src/display/boot/refusal/kernel.rs"]
mod kernel;

#[path = "../../../nonos-bootloader/src/display/boot/refusal/platform.rs"]
mod platform;

#[path = "../../../nonos-bootloader/src/display/boot/refusal/policy.rs"]
mod policy;

pub use advice::{advice, Advice};
pub use draw::draw_card;
pub use kernel::KERNEL;
pub use platform::PLATFORM;
pub use policy::POLICY;
