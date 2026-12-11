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

//! `mask`: sets or clears the mask bit of the redirection entry of a GSI.

use super::super::error::{IoApicError, IoApicResult};
use super::super::mmio::redtbl_update;
use super::super::ops_helpers::locate;

pub fn mask(gsi: u32, masked: bool) -> IoApicResult<()> {
    let (chip, idx) = locate(gsi).ok_or(IoApicError::GsiNotFound)?;
    // SAFETY: chip.mmio is the window init mapped over this chip for the life of the kernel, and
    // locate keeps idx below its redirection count.
    unsafe {
        redtbl_update(chip.mmio, idx, |low, high| {
            if masked {
                (low | (1 << 16), high)
            } else {
                (low & !(1 << 16), high)
            }
        });
    }
    Ok(())
}
