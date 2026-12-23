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

use super::wire::response_code;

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

/// How long to wait before each further try of one command, in milliseconds:
/// 2.5 s in all.
pub const PAUSES_MS: [u32; 8] = [10, 20, 40, 80, 160, 320, 640, 1280];

/// The most one boot waits for its TPM, over every command: a TPM that is never
/// ready costs this once, and each command after it is sent a single time.
pub const BOOT_WAIT_MS: u32 = 10_000;
/// Waited this long, the boot says what it waits for.
pub const SAY_AFTER_MS: u32 = 300;

/// The wait of this boot with `ms` more on top of `waited`; None past the most.
pub fn wait_more(waited: u32, ms: u32) -> Option<u32> {
    waited.checked_add(ms).filter(|total| *total <= BOOT_WAIT_MS)
}

/// The answers a TPM gives when it did not run the command and will take the
/// same bytes later (TPM 2.0 Part 2, 6.6.3): YIELDED, TESTING, NV_RATE, RETRY
/// and NV_UNAVAILABLE. LOCKOUT is not one: it passes in minutes at best.
pub fn runs_later(rc: u32) -> bool {
    matches!(rc, 0x908 | 0x90A | 0x920 | 0x922 | 0x923)
}

/// Send `cmd` by `once`, again after each pause while the TPM says later and
/// `pause` grants the wait. The last answer stands, whatever it is; a command not sent is not sent again.
pub fn persist<E>(
    cmd: &[u8],
    resp: &mut [u8],
    mut once: impl FnMut(&[u8], &mut [u8]) -> Result<usize, E>,
    mut pause: impl FnMut(u32) -> bool,
) -> Result<usize, E> {
    let mut n = once(cmd, resp)?;
    for ms in PAUSES_MS {
        let later = n >= 10 && response_code(resp).is_some_and(runs_later);
        if !later || !pause(ms) {
            break;
        }
        /* An answer that is not written whole must not read as the last one. */
        resp.fill(0);
        n = once(cmd, resp)?;
    }
    Ok(n)
}
