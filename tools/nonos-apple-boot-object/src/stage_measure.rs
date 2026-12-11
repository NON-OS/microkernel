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

//! The measurement of the stage from its build, as the stage takes it of
//! itself (nonos_boot_measure::apple_stage): the raw image to `__load_end`,
//! the relocation table where the ELF of the stage says it lies. Shared with
//! `nonos-stark-enroll apple-stage1`, which enrols it.

use nonos_boot_measure::apple_stage::apple_stage1;

use crate::elf_symbol::symbol;

/// The measurement of `raw`, the stage `elf` was copied out to.
pub fn of(raw: &[u8], elf: &[u8]) -> Result<[u8; 32], String> {
    let at = |name: &str| {
        symbol(elf, name)
            .map_err(|e| format!("{name}: {e:?}"))
            .and_then(|v| usize::try_from(v).map_err(|_| format!("{name}: out of range")))
    };
    let (start, end, load) = (at("__rela_start")?, at("__rela_end")?, at("__load_end")?);
    let image = raw.get(..load).ok_or("the raw stage ends before __load_end")?;
    apple_stage1(image, (start, end)).map_err(|e| format!("relocation table refused: {e:?}"))
}
