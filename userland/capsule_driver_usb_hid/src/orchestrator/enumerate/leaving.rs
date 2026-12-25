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

//! Devices gone while the input queue was full. A button whose release the
//! queue refused stayed down in the input router, and the drag it began
//! went on until the next click. Each such device is asked again on every
//! pass of the poll loop and posts only the releases it still owes, until
//! it has let go of everything. At most LEAVING_MAX are kept, the one gone
//! longest given up first, so a queue that never drains holds no more.

use alloc::vec::Vec;

use crate::hid::Device;

pub const LEAVING_MAX: usize = 8;

#[derive(Default)]
pub struct Leaving {
    devs: Vec<Device>,
}

impl Leaving {
    pub fn new() -> Self {
        Self { devs: Vec::new() }
    }

    /// Keep `dev`, whose let-go the input queue refused in part.
    pub fn keep(&mut self, dev: Device) {
        if self.devs.len() >= LEAVING_MAX {
            self.devs.remove(0);
        }
        self.devs.push(dev);
    }

    /// Ask each again; one that has let go of everything is dropped.
    pub fn let_go(&mut self) {
        self.devs.retain_mut(|d| !d.release_all());
    }
}
