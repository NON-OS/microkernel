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
//! The publish ask on the kernel strip (MkWorkbenchConsent ASK_PUBLISH,
//! APPLY_PUBLISH and WITHDRAW_PUBLISH), which only the keyring may make. The
//! kernel shows the app, release and digest in its own words, takes the code
//! typed back, and writes the decision record; the answer binds the exact
//! digest and nonce.

use nonos_libc::syscall_raw;

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

pub(super) const WORKBENCH_CONSENT: i64 = tag4(b"MWBC");
const ASK_PUBLISH: u64 = 7;
const APPLY_PUBLISH: u64 = 8;
const WITHDRAW_PUBLISH: u64 = 9;

/// The ticket of the ask, or the kernel errno.
/// `quoted`: a receipt quoted at publish is bound to this ask (ADR 0003).
pub fn ask(
    digest: &[u8; 32],
    nonce: &[u8; 16],
    release: u64,
    app: &[u8],
    quoted: bool,
) -> Result<u64, i64> {
    let mut rec = [0u8; 57];
    rec[..32].copy_from_slice(digest);
    rec[32..48].copy_from_slice(nonce);
    rec[48..56].copy_from_slice(&release.to_le_bytes());
    rec[56] = u8::from(quoted);
    let (r, n, len) = (rec.as_ptr() as u64, app.as_ptr() as u64, app.len() as u64);
    // SAFETY: the kernel reads 57 bytes at `r` and `len` bytes at `n`, both from
    // borrowed buffers that live for the call.
    let rc = unsafe { syscall_raw(WORKBENCH_CONSENT, [ASK_PUBLISH, r, n, len, 0, 0]) };
    if rc < 0 {
        Err(rc)
    } else {
        Ok(rc as u64)
    }
}

/// EINPROGRESS until the person answers, then 0 once for an approval of
/// exactly this digest and nonce, or the refusal.
pub fn apply(ticket: u64, digest: &[u8; 32], nonce: &[u8; 16]) -> i64 {
    let mut binding = [0u8; 48];
    binding[..32].copy_from_slice(digest);
    binding[32..].copy_from_slice(nonce);
    let b = binding.as_ptr() as u64;
    // SAFETY: the kernel reads 48 bytes at `b`, a buffer borrowed for the call.
    unsafe { syscall_raw(WORKBENCH_CONSENT, [APPLY_PUBLISH, ticket, b, 0, 0, 0]) }
}

/// The ask taken back off the strip; the kernel errno when it was not
/// there any more, which changes nothing here.
pub fn withdraw(ticket: u64) -> i64 {
    // SAFETY: the call passes only integers; the kernel reads no memory.
    unsafe { syscall_raw(WORKBENCH_CONSENT, [WITHDRAW_PUBLISH, ticket, 0, 0, 0, 0]) }
}
