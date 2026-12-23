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

//! What the loader checked of the kernel, as it wrote it in
//! `ZkAttestation::proof`. The answer is the loader's alone: how this kernel
//! was built says nothing about the check that let it start.

/// The path to the root holds and so does the STARK.
pub const PROOF_STARK: u8 = 1;
/// The path to the root holds and no STARK was checked.
pub const PROOF_PATH_ONLY: u8 = 2;

/// The verdict every reader is given: 0 with nothing verified, else one of
/// the two above. STARK needs both words of the loader. One that says less,
/// or a value this kernel does not know, is a path and no more.
pub const fn proof_said(verified: u8, proof: u8) -> u8 {
    match (verified, proof) {
        (0, _) => 0,
        (1, PROOF_STARK) => PROOF_STARK,
        _ => PROOF_PATH_ONLY,
    }
}

/// Whether a kernel may start its first program on `said`. A release goes on
/// with a STARK alone; any other kernel goes on and shows what it was told.
pub const fn may_start(said: u8, release: bool) -> bool {
    !release || said == PROOF_STARK
}

/// The line of the boot log for `proof_said`.
pub const fn proof_line(said: u8) -> &'static [u8] {
    match said {
        0 => b"[NONOS] Kernel proof: NONE",
        PROOF_STARK => b"[NONOS] Kernel proof: STARK VERIFIED",
        _ => b"[NONOS] Kernel proof: PATH ONLY, NO STARK",
    }
}
