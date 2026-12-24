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

//! The warning the System section shows on a boot without DMA protection.

use super::proofs::judge::facts::Dma;

/// The reach of devices from the boot flags. The worst of them counts.
pub const fn reach(open: bool, shared: bool) -> Dma {
    match (open, shared) {
        (true, _) => Dma::Open,
        (false, true) => Dma::Shared,
        (false, false) => Dma::Held,
    }
}

/// The warning from boot flags. An exact label needs both bits.
pub const fn boot_warning(unconfined: bool, allowlist: bool) -> Option<&'static [u8]> {
    match (unconfined, allowlist) {
        (true, true) => Some(b"No DMA protection: dma-allowlist"),
        (false, false) => None,
        _ => Some(b"No DMA protection"),
    }
}

/// Why no disk is there after a start from one with no IOMMU.
pub const fn no_disk(missing: bool) -> Option<&'static [u8]> {
    if missing {
        Some(b"Not found where the loader read it")
    } else {
        None
    }
}
