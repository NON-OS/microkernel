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

//! A disk installed with a tools partition, driven step by step as an
//! installer drives it. Mounted beside `mem_disk`, `files` and `entropy`.

use crate::entropy;
use crate::mem_disk::MemDisk;
use nonos_disk::{NonosImage, Plan, Progress, Receipt, Session, StoreImage};

/// `disk` installed with tools, from whatever it held, to its receipt.
pub fn install_with_tools<'a>(disk: &mut MemDisk, image: &NonosImage<'a>) -> Receipt<'a> {
    let plan = Plan::with_tools(disk.sectors, image, StoreImage::empty(), entropy::ENTROPY);
    let mut session = Session::new(plan.expect("a plan with tools"));
    loop {
        if let Progress::Done(r) = session.step(disk, 1 << 22).expect("a step") {
            return r;
        }
    }
}
