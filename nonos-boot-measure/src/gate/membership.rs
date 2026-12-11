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

//! Admit boot artifacts against the measured bytes and their enrolled root.

use nonos_attest_path::{boot_context, parse_v4, root_words, verify, Kind, MAGIC_V5};
use nox_verify::attest::words;
use nox_verify::gate::Refusal;
use nox_verify::statements::ATTEST;

use super::error::BootError;
use super::slot::verify_slot;

/// The epoch shared by the boot measurement and enrolment contexts.
pub const BOOT_EPOCH: u64 = 1;
/// The path depth shared by boot enrolment and verification.
pub const DEPTH: usize = nonos_attest_path::DEPTH_V5;

/// Check the bootloader measurement against its signed root.
/// Refuse a trailer that fails the format, path or proof checks.
pub fn membership(
    root: &[u8; 32],
    measurement: &[u8; 32],
    trailer: &[u8],
) -> Result<(), BootError> {
    let ctx = boot_context(measurement, BOOT_EPOCH);
    #[cfg(feature = "dev-attest")]
    if trailer.starts_with(&nonos_attest_path::MAGIC) {
        return verify(root, DEPTH, Kind::Bootloader, &ctx, trailer)
            .then_some(())
            .ok_or(BootError::Path);
    }
    check(root, Kind::Bootloader, &ctx, trailer)
}

/// Check the kernel measurement under the root embedded in the loader.
/// Refuse a zero root or a trailer that fails the format, path or proof checks.
pub fn kernel_membership(
    root: &[u8; 32],
    measurement: &[u8; 32],
    trailer: &[u8],
) -> Result<(), BootError> {
    if *root == [0; 32] {
        return Err(BootError::Root);
    }
    check(root, Kind::Kernel, &boot_context(measurement, BOOT_EPOCH), trailer)
}

fn check(root: &[u8; 32], kind: Kind, ctx: &[u8], trailer: &[u8]) -> Result<(), BootError> {
    if trailer.starts_with(&MAGIC_V5) {
        #[cfg(feature = "dev-attest")]
        return nonos_attest_path::verify_v5(root, kind, ctx, trailer)
            .then_some(())
            .ok_or(BootError::Path);
        #[cfg(not(feature = "dev-attest"))]
        return Err(BootError::ProofRequired);
    }
    let v = parse_v4(trailer, kind, ATTEST.max_proof_bytes).ok_or(BootError::Trailer)?;
    if !verify(root, DEPTH, kind, ctx, v.path) {
        return Err(BootError::Path);
    }
    let root = root_words(root).ok_or(BootError::Root)?;
    let publics = words(root, ctx, kind as u64).ok_or(BootError::Root)?;
    verify_slot(v.proof, &publics).map_err(|r| BootError::Proof(code(r)))
}

const fn code(r: Refusal) -> u32 {
    match r {
        Refusal::Format => nox_verify::Refusal::Header.code(),
        Refusal::Seven(r) => r.code(),
        Refusal::Eight(_) => 8,
    }
}
