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

//! The policy store as a keyboard driver's layout watch finds and asks it,
//! with the shipping `Watch` mounted beside it: a test sets what the store
//! holds, or that it does not answer, and reads back the asks made.

use std::cell::{Cell, RefCell};

use nonos_policy_proto::Field;

#[path = "../../policy_client/src/watch.rs"]
pub mod watch;

thread_local! {
    /// The layout the store holds; None: it does not answer.
    static HELD: Cell<Option<u8>> = const { Cell::new(None) };
    /// The timeouts of the asks made, in order.
    static ASKS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

pub fn lookup() -> Option<u32> {
    Some(7)
}

pub fn get_u8_within(_port: u32, field: Field, timeout_ms: u64) -> Option<u8> {
    ASKS.with(|a| a.borrow_mut().push(timeout_ms));
    matches!(field, Field::KeyboardLayout).then(|| HELD.with(Cell::get)).flatten()
}

/// The store holds `layout` from now on (None: it does not answer).
pub fn hold(layout: Option<u8>) {
    HELD.with(|h| h.set(layout));
}

/// The timeouts of the asks made since the last take.
pub fn asks() -> Vec<u64> {
    ASKS.with(|a| core::mem::take(&mut *a.borrow_mut()))
}
