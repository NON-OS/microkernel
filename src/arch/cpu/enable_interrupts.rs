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

//! `enable_interrupts`: unmasks interrupts on this CPU through `ArchOps`.

use crate::arch::abi::ArchOps;
use crate::arch::Arch;

#[inline(always)]
pub fn enable_interrupts() {
    // SAFETY: unmasking lets this CPU take interrupts, whose vectors are
    // installed before anything that calls this runs.
    unsafe { Arch::enable_interrupts() }
}
