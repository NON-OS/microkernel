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

//! What each source counts for toward a seed, pure. The CPU random
//! instructions and a device that vouched for its bytes (the firmware
//! EFI_RNG_PROTOCOL, handed over with RNG_FIRMWARE, and TPM2_GetRandom)
//! count in full. The bytes of the entropy capsule count for at most MAX_CREDIT,
//! so they are never enough alone. Timer jitter, clocks and addresses are
//! mixed in and never counted. kernel_proofs::entropy_health.

pub(crate) const SEED_BYTES: usize = 32;
pub(crate) const MAX_CREDIT: usize = SEED_BYTES / 2;
const _: () = assert!(MAX_CREDIT < SEED_BYTES);

/// Whether `cpu` bytes from the CPU, `device` bytes a device vouched for and
/// `capsule` bytes held make a seed.
pub(crate) fn enough(cpu: usize, device: usize, capsule: usize) -> bool {
    cpu.saturating_add(device).saturating_add(capsule.min(MAX_CREDIT)) >= SEED_BYTES
}
