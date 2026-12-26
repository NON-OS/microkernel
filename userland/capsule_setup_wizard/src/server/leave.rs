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

//! The end of setup: its layer off the screen and its grabs given back, so
//! the first key and the first click after it reach the desktop.

use nonos_libc::mk_exit;

use crate::clients::{compositor, input_router};
use crate::state::Context;

pub fn leave(ctx: &Context, code: i32) -> ! {
    let _ = input_router::release(ctx.router_port, 1);
    let _ = compositor::push_scene_remove(ctx.compositor_port, 3);
    mk_exit(code)
}
