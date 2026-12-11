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

use crate::crypto::util::rng::boot_rule::{decide, Seeded};
use crate::crypto::util::rng::{self, Device};
use crate::sys::serial;

/// The entropy rule of the boot (rng::boot_rule): the random instruction of the CPU,
/// else the firmware EFI_RNG_PROTOCOL seed the loader vouched for, else
/// TPM2_GetRandom, asked here because ACPI, and so the TPM, is reachable
/// now. With none of them the boot stops by name: timer jitter alone never
/// seeds it. The bytes of the entropy capsule come later and are never enough
/// alone.
pub(super) fn init_entropy() {
    let cpu = rng::has_cpu_entropy() || rng::has_cpu_random();
    match decide(cpu, rng::vouched(Device::Firmware), tpm_seed) {
        Ok(Seeded::Cpu) => serial::println(b"[NONOS] Entropy: CPU RNG"),
        Ok(Seeded::Firmware) => {
            serial::println(b"[NONOS] Entropy: no CPU RNG; the firmware's EFI_RNG_PROTOCOL seed")
        }
        Ok(Seeded::Tpm) => serial::println(b"[NONOS] Entropy: no CPU RNG; TPM2_GetRandom"),
        Err(_) => {
            serial::println(
                b"[FATAL] entropy: no source a device vouches for: no RDSEED or RDRAND, no EFI_RNG_PROTOCOL seed, no TPM; refusing to boot",
            );
            // On the screen too: a machine with no serial in reach shows it.
            crate::sys::boot_log::error(
                "entropy: no source a device vouches for; refusing to boot",
            );
            crate::arch::halt_loop();
        }
    }
}

/// 32 bytes from the TPM, mixed into the generator of the kernel and held for the
/// next seed made. False when there is no TPM or it would not answer.
fn tpm_seed() -> bool {
    let Ok(mut seed) = crate::security::tpm::random::get_random() else {
        return false;
    };
    let mixed = rng::seed_from_bootloader(&seed).is_ok();
    if mixed {
        rng::vouch(Device::Tpm, &seed);
    }
    for b in seed.iter_mut() {
        // SAFETY: `b` is a live, exclusively borrowed byte of `seed`.
        unsafe { core::ptr::write_volatile(b, 0) };
    }
    mixed
}
