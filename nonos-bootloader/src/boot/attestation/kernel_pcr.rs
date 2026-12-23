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

//! The kernel in PCR 9: the one this boot starts and the root it was admitted
//! under, once, after the last choice that can change either. A late choice
//! in the menu or in kernel setup checks a kernel again and extends nothing,
//! so PCR 9 has one value for one kernel however the boot reached it. That
//! value is the same on every machine for one release, so the release can
//! sign it:
//!
//!   PCR9 = SHA-256(0^32 || SHA-256(SHA-256(kernel_blake3 || kernel_attest_root)))
//!
//! the inner hash from `extend_pcr_measurement`, the outer from the TCG2
//! extend.

use uefi::prelude::*;

use crate::kernel_verify::CryptoVerifyResult;
use crate::log::logger::log_warn;
use crate::security::{extend_pcr_measurement, PCR_KERNEL};

/// Measure the kernel the gate admitted. A failed extend is not fatal:
/// nothing bound to PCR 9 unseals, which fails closed.
pub fn measure_kernel(st: &mut SystemTable<Boot>, crypto: &CryptoVerifyResult) {
    let mut composite = [0u8; 64];
    composite[..32].copy_from_slice(&crypto.kernel_hash_full);
    composite[32..].copy_from_slice(&crypto.attest_policy().kernel_root);
    if !extend_pcr_measurement(st, PCR_KERNEL, &composite) {
        log_warn("tpm", "the admitted kernel was not measured into PCR 9");
    }
}
