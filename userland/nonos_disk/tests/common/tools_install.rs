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
//! installer drives it: the gate passing, the region of the test stick
//! copied before the table. Mounted beside `entropy`, `files`,
//! `install_run`, `install_target`, `mem_disk`, `tools_started` and
//! `tools_stick`.

use crate::install_run::run;
use crate::install_target::target;
use crate::mem_disk::MemDisk;
use crate::tools_started::started;
use crate::tools_stick;
use nonos_disk::{NonosImage, Receipt};

/// `disk` installed with tools, from whatever it held, to its receipt.
pub fn install_with_tools<'a>(disk: &mut MemDisk, image: &NonosImage<'a>) -> Receipt<'a> {
    let taken = std::mem::replace(disk, MemDisk::new(0));
    let mut stick = tools_stick::stick();
    let mut install = started(target(taken), image, &mut stick);
    let receipt = run(&mut install, &mut stick).expect("the install");
    *disk = install.into_target().disk;
    *receipt
}
