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

//! Boot security entry: log the loader's verdicts from the handoff, and
//! apply then wipe the loader's RNG seed.

use crate::boot::handoff::types::proof_said::{proof_line, proof_said};
use crate::boot::handoff::BootHandoffV1;
use crate::sys::serial;

pub fn log_security_status(handoff: &BootHandoffV1) {
    serial::println(b"[NONOS] === Security Status ===");
    if handoff.meas.kernel_sig_ok != 0 {
        serial::println(b"[NONOS] Kernel signature: VERIFIED");
    } else {
        serial::println(b"[NONOS] Kernel signature: NOT VERIFIED");
    }
    serial::println(proof_line(proof_said(handoff.zk.verified, handoff.zk.proof)));
    if handoff.meas.secure_boot != 0 {
        serial::println(b"[NONOS] Secure Boot: ENABLED");
    } else {
        serial::println(b"[NONOS] Secure Boot: DISABLED");
    }
    serial::println(b"[NONOS] ========================");
}

/// Applies the seed of the bootloader to the kernel CSPRNG. It runs from
/// `init_core_systems`, before the boot nonce and the token signing key are
/// drawn, so that on a CPU with no random instruction they are drawn from
/// this seed rather than refused.
pub fn apply_boot_seed() {
    match crate::boot::handoff::get_handoff() {
        Some(handoff) => log_entropy(handoff),
        None => serial::println(b"[NONOS] RNG seed: no handoff"),
    }
}

fn log_entropy(handoff: &BootHandoffV1) {
    // The seed itself is never printed. It is the contribution of the bootloader to
    // the kernel CSPRNG, and a console log of any part of it narrows the search
    // for everything later derived from it. Report only whether it arrived.
    let has_entropy = handoff.rng.seed32.iter().any(|&b| b != 0);
    if has_entropy {
        serial::println(b"[NONOS] RNG seed: AVAILABLE - applying...");
        if let Err(_) = crate::crypto::rng::seed_from_bootloader(&handoff.rng.seed32) {
            serial::println(b"[NONOS] RNG seed: FAILED TO APPLY");
        } else {
            // Counted toward a later seed only when the loader says the
            // the EFI_RNG_PROTOCOL of the firmware made it; otherwise it is the
            // loader counter and clock, mixed in and never counted.
            if handoff.has_flag(crate::boot::handoff::flags::RNG_FIRMWARE) {
                crate::crypto::util::rng::vouch(
                    crate::crypto::util::rng::Device::Firmware,
                    &handoff.rng.seed32,
                );
                serial::println(b"[NONOS] RNG seed: from the firmware's EFI_RNG_PROTOCOL");
            }
            // Consumed, so it has no reason to stay in the handoff page for
            // the life of the system.
            crate::boot::handoff::wipe_boot_seed();
            serial::println(b"[NONOS] RNG seed: APPLIED SUCCESSFULLY");
        }
    } else {
        serial::println(b"[NONOS] RNG seed: ALL ZEROS - bootloader entropy missing!");
    }
}
