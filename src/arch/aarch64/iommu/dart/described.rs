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

//! The DARTs the device tree of the boot describes, kept from boot for the DART
//! backend to bring up (`arch::fdt::find::dart`). Set once; a second call
//! changes nothing.

// Pre-MMU safe: no atomic swap while the boot CPU runs untranslated.
use crate::arch::aarch64::boot_cell::BootOnce as Once;

use crate::arch::fdt::find::dart::Darts;
use crate::arch::fdt::FdtError;

static DESCRIBED: Once<Result<Darts, FdtError>> = Once::new();

/// # Safety
/// The window of each DART is as the device tree gives it; bring-up maps and
/// drives the registers there.
pub unsafe fn describe(darts: Result<Darts, FdtError>) {
    DESCRIBED.call_once(|| darts);
}

/// What the tree described: the DARTs, why none was taken, or None before
/// boot recorded either.
pub fn described() -> Option<&'static Result<Darts, FdtError>> {
    DESCRIBED.get()
}
