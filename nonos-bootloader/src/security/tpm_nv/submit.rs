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

//! The transport the floor runs over: TCG2 on the machine, a scripted TPM or
//! swtpm in the host proofs. Pure.

/// A command and its answer buffer to the bytes answered, `None` if unsent.
pub trait Submit: FnMut(&[u8], &mut [u8]) -> Option<usize> {}
impl<F: FnMut(&[u8], &mut [u8]) -> Option<usize>> Submit for F {}

/// The longest answer any floor command gets: NV_ReadPublic and the
/// VerifySignature ticket are the largest, well under this.
pub const ANSWER_MAX: usize = 512;

/// Send `cmd`; the answer buffer and how much of it was answered.
pub fn send(submit: &mut impl Submit, cmd: &[u8]) -> Option<([u8; ANSWER_MAX], usize)> {
    let mut resp = [0u8; ANSWER_MAX];
    let n = submit(cmd, &mut resp)?;
    (n <= ANSWER_MAX).then_some((resp, n))
}
