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

//! A codec as the walk described it: its address, identity, function group
//! and the widgets recorded under it, up to MAX_WIDGETS.

use super::widget::{Widget, MAX_WIDGETS};

pub struct Codec {
    pub cad: u8,
    pub vendor_id: u32,
    pub subsystem_id: u32,
    pub afg: u8,
    pub gpio_count: u8,
    pub widgets: [Widget; MAX_WIDGETS],
    pub n: usize,
}

impl Codec {
    pub const fn new(cad: u8) -> Self {
        Codec {
            cad,
            vendor_id: 0,
            subsystem_id: 0,
            afg: 0,
            gpio_count: 0,
            widgets: [Widget::empty(0); MAX_WIDGETS],
            n: 0,
        }
    }

    pub fn get(&self, nid: u8) -> Option<&Widget> {
        self.widgets[..self.n].iter().find(|w| w.nid == nid)
    }

    pub fn all(&self) -> &[Widget] {
        &self.widgets[..self.n]
    }

    /// Append a widget; false when the description is full.
    pub fn push(&mut self, w: Widget) -> bool {
        if self.n >= MAX_WIDGETS {
            return false;
        }
        self.widgets[self.n] = w;
        self.n += 1;
        true
    }
}
