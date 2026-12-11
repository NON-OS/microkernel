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

//! The CR4 bits every CPU carries whatever it started from. Pure, so
//! kernel_proofs checks it by path.
//!
//! An application processor starts from the reset value of CR4 and the boot CPU
//! from whatever firmware left, so MCE and DE differed between them: an AP
//! took a machine check as a shutdown rather than #MC (NKA-2026-153). Each
//! is set where CPUID reports it; nothing else in the register is touched.

/// Debugging extensions, bit 3.
pub(crate) const DE: u64 = 1 << 3;
/// Machine-check exceptions, bit 6.
pub(crate) const MCE: u64 = 1 << 6;

/// `cr4` with DE and MCE set where the part has them.
pub(crate) const fn with_baseline(cr4: u64, have_de: bool, have_mce: bool) -> u64 {
    let mut out = cr4;
    if have_de {
        out |= DE;
    }
    if have_mce {
        out |= MCE;
    }
    out
}
