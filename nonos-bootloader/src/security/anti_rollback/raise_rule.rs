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

//! What a boot does when the TPM floor was not raised to the kernel's index
//! (NKA-2026-006). A boot path the release did not approve, a PCR 4 no
//! approval covers, holds the floor and raises nothing on every profile: a
//! firmware change or another boot option never stops a boot, and the floor
//! shadow keeps the index for the next boot on an approved path. A raise the
//! TPM refused although an approval covers this PCR 4 points to a tampered
//! pair or a broken TPM, and stops the profiles that need a TPM floor. Pure.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raise {
    /// The floor is at the kernel's index.
    Raised,
    /// No approval covers this boot's PCR 4: the floor is held, said once.
    HeldUnapproved,
    /// An approved raise failed on a profile that needs a TPM floor.
    Stop,
    /// An approved raise failed elsewhere: said, and the boot goes on.
    Warn,
    /// No TPM: the floor check already said rollback is off.
    Quiet,
}

/// `raised`: the floor reached the index. `covered`: an approval covers this
/// PCR 4. `tpm`: a TPM answers.
pub fn raise_rule(raised: bool, covered: bool, tpm: bool, profile_requires_tpm: bool) -> Raise {
    match (raised, tpm, covered) {
        (true, _, _) => Raise::Raised,
        (false, false, _) if profile_requires_tpm => Raise::Stop,
        (false, false, _) => Raise::Quiet,
        (false, true, false) => Raise::HeldUnapproved,
        (false, true, true) if profile_requires_tpm => Raise::Stop,
        (false, true, true) => Raise::Warn,
    }
}
