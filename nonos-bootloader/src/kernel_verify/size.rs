// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Conditions required to measure a kernel image.

/// The signature and minimum kernel body must fit in the image.
pub const MIN_KERNEL_SIZE: usize = 64 + 1024;

/// Refuse an unavailable verification key store or an image below the minimum size.
pub fn measurement_ready(keys_ready: bool, bytes: usize) -> Result<(), &'static str> {
    if !keys_ready {
        return Err("kernel measurement initialization failed");
    }
    if bytes < MIN_KERNEL_SIZE {
        return Err("kernel too small for measurement");
    }
    Ok(())
}
