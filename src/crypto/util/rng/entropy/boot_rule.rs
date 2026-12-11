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

//! Where the first seed of a boot comes from, pure: the random instruction of the CPU,
//! else the EFI_RNG_PROTOCOL of the firmware bytes the loader vouched for, else
//! TPM2_GetRandom, asked only when the two before it are missing. With none
//! of them the boot is refused: timer jitter alone never seeds a boot.
//! kernel_proofs::entropy_health.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seeded {
    Cpu,
    Firmware,
    Tpm,
}

/// No source a device vouches for answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoSource;

pub fn decide(cpu: bool, firmware: bool, tpm: impl FnOnce() -> bool) -> Result<Seeded, NoSource> {
    if cpu {
        return Ok(Seeded::Cpu);
    }
    if firmware {
        return Ok(Seeded::Firmware);
    }
    if tpm() {
        return Ok(Seeded::Tpm);
    }
    Err(NoSource)
}
