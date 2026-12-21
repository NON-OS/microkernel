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

//! `read_blob` copies one capsule artifact out of user memory, refusing a
//! length outside its bound before allocating; compile-time asserts tie the
//! bounds to what the manifest, certificate and trailer decoders accept.

use super::bounds::{admitted, pieces, Artifact, ARGS_MAX, RECORD_MAX, TRAILER_MAX};
use super::copied::Copied;
use crate::crypto::asymmetric::alg_id::{MAX_PUBKEY_BYTES, MAX_SIG_BYTES};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM};
use crate::usercopy::UsercopyError;

/*
 * The bounds in bounds.rs, held to what the decoders accept. Each term is
 * the most a field may encode as; 8 KiB covers every fixed header field,
 * namespace, glob, metadata and per-entry length together, which come to
 * under 2 KiB.
 */
const _: () = {
    use crate::security::capsule_manifest as m;
    use crate::security::nonos_id_cert as c;
    assert!(
        c::MAX_PUBLISHER_KEYS * MAX_PUBKEY_BYTES
            + c::MAX_TRUST_ANCHOR_SIGNATURES * MAX_SIG_BYTES
            + 8192
            <= RECORD_MAX
    );
    assert!(
        m::MAX_PUBLISHER_SIGNATURES * MAX_SIG_BYTES
            + m::MAX_ENDPOINTS * (6 + m::MAX_ENDPOINT_NAME_LEN)
            + 8192
            <= RECORD_MAX
    );
    // Magic, kind and path length; the v3 path at its deepest; the proof
    // length and the largest proof any parameter id carries.
    let depth = nonos_attest_path::MAX_DEPTH;
    assert!(
        13 + (9 + 32 * depth + depth.div_ceil(8)) + 4 + nonos_attest_path::MAX_PROOF_V4
            <= TRAILER_MAX
    );
    assert!(ARGS_MAX == crate::process::ARGV_BYTES_MAX);
};

/*
 * Copy one artifact out of user memory, refusing a length outside its
 * bound before anything is allocated or copied. Returns a negative errno on
 * a bad length or a fault.
 *
 * The copy goes a piece at a time and yields the CPU between pieces. A
 * kernel-mode tick does not switch threads, so a 16 MiB image copied in one
 * go held its CPU for as long as a second under emulation, and every other
 * thread on it waited. The blob is on the shelf at every yield (copied.rs),
 * so a kill there frees it at the teardown; each piece validates and walks
 * its user range afresh, so a range unmapped meanwhile faults rather than
 * being read. The caller may rewrite its buffer between pieces; what is
 * checked later is this copy.
 */
pub(crate) fn read_blob(kind: Artifact, ptr: u64, len: u32) -> Result<Copied, i64> {
    if !admitted(kind, len) {
        return Err(ERRNO_INVAL);
    }
    let n = len as usize;
    if crate::usercopy::validate_user_read(ptr, n).is_err() {
        return Err(ERRNO_FAULT);
    }
    // The length is in bounds by now, so a size refusal is a heap that
    // cannot hold the blob.
    let blob = crate::usercopy::take_buffer(n).map_err(|_| ERRNO_NOMEM)?;
    let kept = Copied::keep(blob)?;
    for (at, k) in pieces(n) {
        if at != 0 {
            crate::sched::yield_now();
        }
        let from = ptr.checked_add(at as u64).ok_or(ERRNO_FAULT)?;
        let piece = crate::usercopy::read_user_bytes(from, k).map_err(|e| match e {
            UsercopyError::SizeTooLarge => ERRNO_NOMEM,
            _ => ERRNO_FAULT,
        })?;
        let mut blob = kept.lend()?;
        blob.extend_from_slice(&piece);
        kept.put_back(blob)?;
    }
    Ok(kept)
}
