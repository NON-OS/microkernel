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

//! Over a real enrolment: the loader fixture of `nonos-boot-measure`, a PE
//! enrolled by `nonos-stark-enroll bootloader` with a real STARK proof.

mod export_tests;
mod image_tests;
mod slot_tests;

use crate::statement::{Slot, Statement};

pub const LOADER: &[u8] =
    include_bytes!("../../../nonos-boot-measure/src/tests/fixture/loader.efi");
pub const TRAILER: &[u8] =
    include_bytes!("../../../nonos-boot-measure/src/tests/fixture/trailer.bin");
pub const ROOT: &[u8; 32] =
    include_bytes!("../../../nonos-boot-measure/src/tests/fixture/root.bin");
pub const PROOF8: &[u8] =
    include_bytes!("../../../nonos-boot-measure/src/tests/fixture/attest8_kernel.bin");

pub fn loader() -> Statement {
    let m = crate::image::measure(Slot::Loader, LOADER).expect("the fixture is a PE");
    Statement::new(Slot::Loader, *ROOT, m).expect("a root of field words")
}
