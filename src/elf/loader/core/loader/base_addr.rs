// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! `load_base`: every image loads at a randomized base, and the load is
//! refused when no randomness answers.

use super::state::DEFAULT_PIE_BASE;
use crate::elf::aslr::AslrManager;
use crate::elf::errors::ElfError;
use crate::memory::addr::VirtAddr;

/// The image is placed at random, or not loaded at all when no randomness
/// answers.
pub(super) fn load_base(aslr: &mut AslrManager) -> Result<VirtAddr, ElfError> {
    let base =
        aslr.randomize_base(DEFAULT_PIE_BASE).ok_or(ElfError::Other("no entropy for ASLR"))?;
    Ok(VirtAddr::new(base))
}
