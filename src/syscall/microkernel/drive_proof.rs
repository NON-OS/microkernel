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

//! `MkDriveProof(role, path_ptr, path_len, image_ptr, image_len, out_ptr)`,
//! under DrivePackages or ForeignExec, for role 1 only (the packages drive):
//! a loader of foreign programs proves what it holds without a right to
//! read the drive, since the answer carries no byte of it.
//! the kernel reads the file at `path` through the drive it kept at boot,
//! every chunk checked against the roots of that header (data_drive/walk.rs),
//! into the proof of the file digest D (nonos_pkg_drive::proof), and computes D
//! again over the caller `image`. They must be equal: the bytes the caller
//! holds are the file of the drive. The answer, 56 bytes at `out_ptr`, is D, the
//! the serial of drive, the file size and the class of the image (0 release, 1 dev),
//! the class of the anchor the drive header verified under. D goes into the
//! the family list of caller under kind DRIVE, as an exec measurement; nothing
//! is granted: no capability, no mapping.
//!
//! ENODEV no drive has the role; EFBIG the file is past PROGRAM_MAX; EIO a
//! root, chunk or read did not check; ESTALE the drive was swapped, dropped
//! or kept again during the walk; EACCES the image is not the file, the same
//! answer as no file at that path, so a caller learns nothing of the drive
//! layout a digest of its own bytes would not tell it.

use nonos_pkg_drive::proof::{FileProof, PIECE_BYTES};

use super::errnos::{ERRNO_ACCES, ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM};
use super::drive_proof_rule::{answer, walk_errno};
use crate::process::foreign::seal::kind::DRIVE;
use crate::hardware::block_device::data_drive::walk::{walk, Walked};

/// The largest file a proof reads: the PROGRAM_MAX of capsule_linux.
pub const MAX_PROOF_BYTES: u64 = 256 << 20;
/// The packages drive.
const PACKAGES: u8 = 1;
const PATH_MAX: u64 = 4096;

pub fn sys_drive_proof(role: u64, path_ptr: u64, path_len: u64, image_ptr: u64, image_len: u64, out_ptr: u64) -> i64 {
    if role != u64::from(PACKAGES) {
        return ERRNO_INVAL;
    }
    let caps = crate::syscall::caps::current_caps_or_default();
    if !caps.can_drive_packages() && !caps.can_foreign_exec() {
        return ERRNO_PERM;
    }
    if path_len == 0 || path_len > PATH_MAX || image_len > MAX_PROOF_BYTES {
        return ERRNO_INVAL;
    }
    if crate::usercopy::validate_user_write(out_ptr, super::drive_proof_rule::PROOF_BYTES).is_err() {
        return ERRNO_FAULT;
    }
    let path = match super::local_image::copy_in(path_ptr, path_len, PATH_MAX as usize) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let w = match walk(PACKAGES, &path, MAX_PROOF_BYTES) {
        Ok(w) => w,
        Err(e) => return walk_errno(e),
    };
    if image_len != w.size {
        return ERRNO_ACCES;
    }
    match image_digest(&path, &w, image_ptr) {
        Ok(d) if d == w.digest => {}
        Ok(_) => return ERRNO_ACCES,
        Err(e) => return e,
    }
    if crate::usercopy::copy_to_user(out_ptr, &answer(&w)).is_err() {
        return ERRNO_FAULT;
    }
    // The exec measurement: D in the family list of the caller, the kernel
    // word that it read this file of the drive and the image is it.
    crate::process::foreign::seal::measured(&w.digest, DRIVE);
    0
}

/// D over the image of the caller, read where it lies a piece at a time.
fn image_digest(path: &[u8], w: &Walked, ptr: u64) -> Result<[u8; 32], i64> {
    let mut proof = FileProof::new(path, w.serial, w.size);
    let mut piece = alloc::vec::Vec::new();
    piece.try_reserve_exact(PIECE_BYTES).map_err(|_| ERRNO_NOMEM)?;
    piece.resize(PIECE_BYTES, 0u8);
    let mut off = 0u64;
    while off < w.size {
        let want = (w.size - off).min(PIECE_BYTES as u64) as usize;
        let at = ptr.checked_add(off).ok_or(ERRNO_FAULT)?;
        crate::usercopy::copy_from_user(at, &mut piece[..want]).map_err(|_| ERRNO_FAULT)?;
        if !proof.piece(&piece[..want]) {
            return Err(ERRNO_ACCES);
        }
        off += want as u64;
        crate::smp::serve_shootdowns();
    }
    proof.done().ok_or(ERRNO_ACCES)
}
