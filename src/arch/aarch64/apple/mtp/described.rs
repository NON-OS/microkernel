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

//! MTP as the device tree of the boot describes it (`arch::fdt::find::mtp`),
//! kept from boot for the driver to bring up. Set once; a second call
//! changes nothing.

// Pre-MMU safe: no atomic swap while the boot CPU runs untranslated.
use crate::arch::aarch64::boot_cell::BootOnce as Once;

use crate::arch::fdt::find::mtp::MtpInfo;
use crate::arch::fdt::FdtError;

static DESCRIBED: Once<Result<Option<MtpInfo>, FdtError>> = Once::new();

pub fn describe(mtp: Result<Option<MtpInfo>, FdtError>) {
    DESCRIBED.call_once(|| mtp);
}

/// MTP, None for a tree without one, or why it was refused; None before
/// boot recorded either.
pub fn described() -> Option<&'static Result<Option<MtpInfo>, FdtError>> {
    DESCRIBED.get()
}
