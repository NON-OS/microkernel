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

//! Surface syscall handlers: register, share, attach, present, vsync wait,
//! fences and release, with frame checks and display mode logging.

mod cap;
mod display_mode;
mod fence;
mod frames;
mod linux_window;
mod present;
mod receiver;
mod register;
mod release;
mod share;

pub(super) use fence::{do_fence_release, do_fence_wait};
pub(super) use present::{do_present, do_vsync_wait};
pub(super) use register::do_register;
pub(super) use release::do_release;
pub(super) use share::{do_attach, do_share};
