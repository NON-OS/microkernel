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

//! Entry for an exception the kernel stack could not take: the frame sits on
//! this CPU overflow stack, and the overflow is reported as fatal.

use crate::arch::aarch64::exceptions::frame::ExceptionFrame;

use super::fatal::stack_overflow;

/// asm/vectors.S, __aarch64_stack_overflow: `frame` on this CPU overflow
/// stack, for an exception the kernel stack could not take.
///
/// # Safety
/// Called only by that vector entry, with `frame` the frame it just saved,
/// live and unaliased until this returns.
#[no_mangle]
pub(crate) unsafe extern "C" fn aarch64_exc_stack_overflow(frame: *mut ExceptionFrame) -> ! {
    // SAFETY: the frame the entry just built, which nothing else holds.
    stack_overflow(unsafe { &*frame })
}
