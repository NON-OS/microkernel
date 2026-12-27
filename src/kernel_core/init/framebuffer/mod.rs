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

//! The boot framebuffer: validation, mapping and adoption, drawing access,
//! takeover and hold state, HiDPI scale, pixel packing, and the refusal
//! and physical window queries.

mod drawing;
mod frame;
mod held;
mod hex;
pub(crate) mod hidpi;
pub(crate) mod init;
mod log;
mod marker;
mod no_fb;
mod packing;
mod report;
mod state;
mod window;
mod wipe;
mod wipe_rule;

pub(crate) use drawing::{drawable, wait_quiet};
pub(crate) use held::{
    end_surrender, end_takeover, leave_no_code, set_gone, set_held, stop_drawing, surrendered,
    taken,
};
pub(crate) use init::init_framebuffer;
pub(crate) use packing::Packing;
pub(crate) use state::{
    boot_frame_len, boot_refusal, framebuffer_phys, framebuffer_state, is_mapped, KernelFramebuffer,
};
pub(crate) use window::phys_window;
pub(crate) use wipe::wipe_boot_frame;
