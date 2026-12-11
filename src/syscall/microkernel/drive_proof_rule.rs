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

//! MkDriveProof answer and refusals, pure: kernel_proofs::drive_proof.

use super::errnos::{ERRNO_ACCES, ERRNO_FBIG, ERRNO_IO, ERRNO_NODEV, ERRNO_NOMEM, ERRNO_STALE};
use crate::hardware::block_device::data_drive::walk::{WalkError, Walked};

/// The bytes of the answer: D, the serial, the size, the class, four zero bytes.
pub(super) const PROOF_BYTES: usize = 56;

pub(super) fn answer(w: &Walked) -> [u8; PROOF_BYTES] {
    let mut out = [0u8; PROOF_BYTES];
    out[..32].copy_from_slice(&w.digest);
    out[32..40].copy_from_slice(&w.serial.to_le_bytes());
    out[40..48].copy_from_slice(&w.size.to_le_bytes());
    out[48..52].copy_from_slice(&class().to_le_bytes());
    out
}

/// The class of the image, which is the class of every drive it keeps: a drive
/// header verifies only under the anchor the image baked.
pub(super) const fn class() -> u32 {
    if cfg!(feature = "nonos-dev-attest") {
        1
    } else {
        0
    }
}

pub(super) fn walk_errno(e: WalkError) -> i64 {
    match e {
        WalkError::NoDrive => ERRNO_NODEV,
        WalkError::NoFile => ERRNO_ACCES,
        WalkError::TooLarge => ERRNO_FBIG,
        WalkError::Unchecked => ERRNO_IO,
        WalkError::Changed => ERRNO_STALE,
        WalkError::NoMemory => ERRNO_NOMEM,
    }
}
