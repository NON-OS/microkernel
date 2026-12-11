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

//! The global `UEFI_MANAGER` instance, its `INITIALIZED` flag and the
//! `is_initialized` query.

use core::sync::atomic::{AtomicBool, Ordering};

use super::core::UefiManager;

pub(crate) static INITIALIZED: AtomicBool = AtomicBool::new(false);

pub static UEFI_MANAGER: UefiManager = UefiManager::new();

pub fn is_initialized() -> bool {
    INITIALIZED.load(Ordering::SeqCst)
}
