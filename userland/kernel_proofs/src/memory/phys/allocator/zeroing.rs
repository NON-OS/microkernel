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

//! The zeroing of the allocator for the host: each frame it is asked to zero is
//! recorded, in order, for the test that asked to read back.

use super::super::types::Frame;
use std::cell::RefCell;

thread_local! {
    static ZEROED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn zero_frame(frame: Frame) {
    ZEROED.with(|z| z.borrow_mut().push(frame.addr()));
}

/// The frames zeroed since the last call, in the order they were zeroed.
pub(crate) fn take_zeroed() -> Vec<u64> {
    ZEROED.with(|z| core::mem::take(&mut *z.borrow_mut()))
}
