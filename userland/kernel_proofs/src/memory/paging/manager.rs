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
//! The unmap of a page of the kernel image, which the stack guards are
//! armed by: each page asked for is recorded, and one chosen page refused.

pub mod api {
    use crate::memory::addr::{PhysAddr, VirtAddr};
    use std::cell::{Cell, RefCell};

    thread_local! {
        static UNMAPPED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
        static REFUSE: Cell<u64> = const { Cell::new(0) };
    }

    pub struct Refused;

    pub fn unmap_image_page(va: VirtAddr) -> Result<PhysAddr, Refused> {
        if va.as_u64() == REFUSE.with(Cell::get) {
            return Err(Refused);
        }
        UNMAPPED.with(|u| u.borrow_mut().push(va.as_u64()));
        Ok(PhysAddr::new(0))
    }

    /// Every page this thread took out of the image.
    pub fn unmapped() -> Vec<u64> {
        UNMAPPED.with(|u| u.borrow().clone())
    }

    /// Refuse to take out the page at `va`.
    pub fn refuse(va: u64) {
        REFUSE.with(|r| r.set(va));
    }
}
