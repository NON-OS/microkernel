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

//! The work of the booting core, from the boot arguments to the kernel tree
//! and the check of the kernel the stage carries.
//!
//! The MMU is off throughout, so every address the tree and the arguments
//! give is used as it is, and every access to device registers is ordered
//! as written. The outcome of each step is kept in `STAGE1_STATUS`, so a stop is
//! told by the last step reached: on a machine through the framebuffer
//! once there is a console, under QEMU through semihosting (feature
//! "semihosting").

mod admit;
mod boot;
mod clock;
mod core_lines;
mod cores;
mod ctxr;
mod evidence;
mod fault;
mod hand_over;
mod image;
pub(crate) mod measure;
mod memory;
mod no_room;
mod probe;
mod probe_core;
mod regs;
mod report;
mod run;
mod split;
mod split_plan;
mod stop;
mod tree;

pub use run::run;
