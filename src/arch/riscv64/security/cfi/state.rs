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

//! The global `ShadowStack` behind a mutex, with enable, status, capacity,
//! push and pop wrappers.

use super::error::CfiError;
use super::stack::{ShadowStack, SHADOW_STACK_CAPACITY};
use spin::Mutex;

static SHADOW_STACK: Mutex<ShadowStack> = Mutex::new(ShadowStack::new());

pub(super) fn enable_shadow_stack() {
    SHADOW_STACK.lock().enable();
}

pub(super) fn shadow_stack_enabled() -> bool {
    SHADOW_STACK.lock().is_enabled()
}

pub(super) const fn shadow_stack_capacity() -> usize {
    SHADOW_STACK_CAPACITY
}

pub(super) fn push_shadow_return(ra: usize) -> Result<(), CfiError> {
    SHADOW_STACK.lock().push(ra)
}

pub(super) fn pop_shadow_return() -> Result<usize, CfiError> {
    SHADOW_STACK.lock().pop()
}
