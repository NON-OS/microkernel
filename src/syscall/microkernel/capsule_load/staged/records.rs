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

//! The records of a staged load (ADR 0004, checks page, steps 3 and 5): each
//! within its bound before anything is taken, then each copied in one piece
//! with no yield, a buffer the call moves into its entry before it next
//! yields (teardown page, the records are the entry from the first byte).

use alloc::vec::Vec;

use super::super::bounds::{admitted, Artifact};
use super::super::request::CapsuleLoadRequest;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM};
use crate::usercopy::UsercopyError;

/// Step 3: the certificate, the manifest and the trailer within their
/// bounds and not empty, the arguments within theirs: EINVAL.
pub(super) fn lengths(req: &CapsuleLoadRequest) -> Result<(), i64> {
    let records = admitted(Artifact::Cert, req.cert_len)
        && admitted(Artifact::Manifest, req.manifest_len)
        && admitted(Artifact::Trailer, req.trailer_len)
        && (req.args_len == 0 || admitted(Artifact::Args, req.args_len));
    records.then_some(()).ok_or(ERRNO_INVAL)
}

/// Step 5: certificate, manifest, trailer and arguments, each in one piece
/// with no yield: EFAULT, or ENOMEM for a heap that cannot hold one.
pub(super) fn copy(req: &CapsuleLoadRequest) -> Result<[Vec<u8>; 4], i64> {
    Ok([
        one(req.cert_ptr, req.cert_len)?,
        one(req.manifest_ptr, req.manifest_len)?,
        one(req.trailer_ptr, req.trailer_len)?,
        one(req.args_ptr, req.args_len)?,
    ])
}

fn one(ptr: u64, len: u32) -> Result<Vec<u8>, i64> {
    let len = usize::try_from(len).map_err(|_| ERRNO_INVAL)?;
    if len == 0 {
        return Ok(Vec::new());
    }
    crate::usercopy::read_user_bytes(ptr, len).map_err(|e| match e {
        UsercopyError::SizeTooLarge => ERRNO_NOMEM,
        _ => ERRNO_FAULT,
    })
}
