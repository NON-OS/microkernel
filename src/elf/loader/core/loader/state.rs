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

//! `ElfLoader`: the state of the loader, and the base a position-independent
//! executable is placed at when nothing else chooses one.

use crate::elf::aslr::AslrManager;

pub(super) const DEFAULT_STATIC_BASE: u64 = 0x400000;
pub(super) const DEFAULT_PIE_BASE: u64 = 0x400000;

/// The state of the loader: the ASLR source it draws a PIE base from. A load
/// maps one image into one address space and keeps nothing of it here.
pub struct ElfLoader {
    pub(super) aslr_manager: AslrManager,
}

impl ElfLoader {
    pub fn new() -> Self {
        Self { aslr_manager: AslrManager::new() }
    }
}
