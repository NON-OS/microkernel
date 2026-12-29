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

//! The NDSH request Settings sends the shell and how it reads the answer,
//! without the IPC call, so the proofs hold it. Whatever the shell sends
//! back, longer, shorter or with a wrong header, reading it never panics.

pub const NDSH_MAGIC: u32 = 0x4E44_5348;
pub const NDSH_VERSION: u16 = 1;
pub const HDR_LEN: usize = 20;
/// The status word that comes before an answer.
pub const STATUS_LEN: usize = 4;
/// The longest body Settings sends.
pub const BODY_MAX: usize = 20;
/// The longest answer: the nine u32s of the arrangement
/// (compositor/src/display/arrange_wire.rs).
pub const ANSWER_MAX: usize = 36;
/// No shell, no answer, or one too short to read.
pub const E_IO: i32 = -5;

/// The request for `op` with `body` in `tx`; its length, or E_IO for a body
/// longer than the shell reads, which is never sent cut.
pub fn request(op: u16, body: &[u8], tx: &mut [u8; HDR_LEN + BODY_MAX]) -> Result<usize, i32> {
    if body.len() > BODY_MAX {
        return Err(E_IO);
    }
    tx.fill(0);
    tx[0..4].copy_from_slice(&NDSH_MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&NDSH_VERSION.to_le_bytes());
    tx[6..8].copy_from_slice(&op.to_le_bytes());
    tx[16..20].copy_from_slice(&(body.len() as u32).to_le_bytes());
    let n = HDR_LEN + body.len();
    tx[HDR_LEN..n].copy_from_slice(body);
    Ok(n)
}

/// How much of the receive buffer to offer for an answer `out` long; E_IO
/// when `out` is longer than any answer, so nothing is ever cut to fit.
pub fn want(out: usize) -> Result<usize, i32> {
    match out <= ANSWER_MAX {
        true => Ok(HDR_LEN + STATUS_LEN + out),
        false => Err(E_IO),
    }
}

/// The answer in `rx`, of which the call said `got` bytes arrived: the
/// status, and on 0 the payload copied whole into `out`.
pub fn answer(rx: &[u8], got: i64, out: &mut [u8]) -> Result<(), i32> {
    let need = want(out.len())?;
    let got = usize::try_from(got).map_err(|_| E_IO)?.min(rx.len());
    let head = rx.get(..HDR_LEN + STATUS_LEN).filter(|_| got >= HDR_LEN + STATUS_LEN);
    let Some(head) = head else { return Err(E_IO) };
    if head[0..4] != NDSH_MAGIC.to_le_bytes() {
        return Err(E_IO);
    }
    match i32::from_le_bytes([head[20], head[21], head[22], head[23]]) {
        0 => {
            let payload = rx.get(HDR_LEN + STATUS_LEN..need).filter(|_| got >= need);
            out.copy_from_slice(payload.ok_or(E_IO)?);
            Ok(())
        }
        e => Err(e),
    }
}
