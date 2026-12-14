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
//! MkWorkbenchConsent QUOTE_PUBLISH, operation 16 (ADR 0003), which only
//! the keyring may make and only a development kernel serves: the record
//! names the developer key of the app, the caps, the receipt and its
//! trailer, and the kernel writes the publish document into `out`. A
//! release kernel has no such operation and answers EINVAL.

use nonos_libc::syscall_raw;

use super::consent::WORKBENCH_CONSENT;

const QUOTE_PUBLISH: u64 = 16;
const EINVAL: i64 = -22;

/// The longest publish document the kernel writes.
pub const PUBLISH_DOC_MAX: usize = 1312;

/// The length of the document written to the front of `out`, or the
/// kernel errno: EAGAIN while quotes are paced, ENODEV with no TPM,
/// EACCES for a program this boot did not start.
pub fn quote_publish(
    app_key: &[u8; 32],
    caps: u64,
    receipt: &[u8],
    trailer: &[u8],
    out: &mut [u8],
) -> Result<usize, i64> {
    let (Ok(r_len), Ok(t_len)) = (u32::try_from(receipt.len()), u32::try_from(trailer.len()))
    else {
        return Err(EINVAL);
    };
    let mut rec = [0u8; 64];
    rec[..32].copy_from_slice(app_key);
    rec[32..40].copy_from_slice(&caps.to_le_bytes());
    rec[40..48].copy_from_slice(&(receipt.as_ptr() as u64).to_le_bytes());
    rec[48..52].copy_from_slice(&r_len.to_le_bytes());
    rec[52..60].copy_from_slice(&(trailer.as_ptr() as u64).to_le_bytes());
    rec[60..64].copy_from_slice(&t_len.to_le_bytes());
    let (at, o, o_len) = (rec.as_ptr() as u64, out.as_mut_ptr() as u64, out.len() as u64);
    // SAFETY: the kernel reads 64 bytes at `at`, the lengths named in it at the
    // receipt and the trailer, and writes at most `o_len` bytes at `o`; each is
    // a slice borrowed for the call.
    let rc = unsafe { syscall_raw(WORKBENCH_CONSENT, [QUOTE_PUBLISH, at, o, o_len, 0, 0]) };
    usize::try_from(rc).map_err(|_| rc)
}
