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

//! The policy store's watch, as the keyboard layout code of the included
//! driver asks it: a test chooses the layout the store holds, per thread.

use std::cell::Cell;

use nonos_policy_proto::Field;

thread_local! {
    static LAYOUT: Cell<Option<u8>> = const { Cell::new(None) };
}

/// The store holds `layout` as the keyboard layout from now on (None: no
/// store is up).
pub fn choose_layout(layout: Option<u8>) {
    LAYOUT.with(|l| l.set(layout));
}

pub struct Watch {
    field: Field,
}

impl Watch {
    pub const fn new(field: Field, _every_ms: u64) -> Watch {
        Watch { field }
    }

    /// The layout the test chose, at every ask.
    pub fn changed(&self, _now_ms: u64) -> Option<u8> {
        matches!(self.field, Field::KeyboardLayout).then(|| LAYOUT.with(Cell::get)).flatten()
    }
}
