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

//! `finish_floating_point_exception`: ends a user process group with SIGFPE
//! after an x87 or SIMD fault, or halts fatally for a kernel fault.

use crate::interrupts::handlers::exceptions::context::ExceptionContext;

pub(crate) fn finish_floating_point_exception(ctx: &ExceptionContext) -> ! {
    if ctx.is_user_mode() {
        crate::process::exit::end_group_on_exception(crate::process::signal::SIGFPE, -8)
    }
    crate::boot::panic::fatal();
}
