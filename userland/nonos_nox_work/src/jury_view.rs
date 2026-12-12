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

//! What a juror reads of NoxJury before it acts (abi/NOX_WORK_V1_CALLS.md,
//! Views): the calldata of panelOf, decisionOf, queueHead and queued, and
//! the fields of a Panel and a Decision the step of jury_step.rs needs, read
//! from the return data of the first two. A field out of its type range or
//! a short answer reads as None, never as a panel.

use alloc::vec::Vec;

use crate::abi::{encode, u64_word, Arg};

pub const PANEL_OF: [u8; 4] = [0xb4, 0x78, 0x79, 0x4e];
pub const DECISION_OF: [u8; 4] = [0x5c, 0x16, 0x46, 0x24];
pub const QUEUE_HEAD: [u8; 4] = [0x96, 0x52, 0x36, 0x44];
pub const QUEUED: [u8; 4] = [0x9f, 0x0c, 0x31, 0x01];

/// jury_state OPEN, DRAWN, RESOLVED, FAILED; APPEALABLE, APPEALED, FINAL.
pub const OPEN: u8 = 1;
pub const DRAWN: u8 = 2;
pub const RESOLVED: u8 = 3;
pub const FAILED: u8 = 4;
pub const APPEALABLE: u8 = 1;
pub const APPEALED: u8 = 2;
pub const FINAL: u8 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    pub round: u8,
    pub state: u8,
    pub revealed: u8,
    pub draw_block: u64,
    pub commit_end: u64,
    pub reveal_end: u64,
    pub jurors: [[u8; 32]; 5],
    pub commits: [[u8; 32]; 5],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub state: u8,
    pub appeal_end: u64,
}

pub fn panel_of(jury: &[u8; 32]) -> Vec<u8> {
    encode(PANEL_OF, &[Arg::Word(*jury)])
}

pub fn decision_of(jury: &[u8; 32]) -> Vec<u8> {
    encode(DECISION_OF, &[Arg::Word(*jury)])
}

pub fn queue_head() -> Vec<u8> {
    encode(QUEUE_HEAD, &[])
}

pub fn queued(at: u64) -> Vec<u8> {
    encode(QUEUED, &[Arg::Word(u64_word(at))])
}

/// The return of panelOf: an offset to the tuple, then 10 words, the
/// jurors, commits and votes, and the offset of the exclusions.
pub fn panel_read(ret: &[u8]) -> Option<Panel> {
    let t = tuple(ret, 26)?;
    let set = |at: usize| core::array::from_fn(|i| t[at + i]);
    Some(Panel {
        round: small(&t[1], 1)? as u8,
        state: small(&t[2], 1)? as u8,
        revealed: small(&t[4], 1)? as u8,
        draw_block: small(&t[5], 8)?,
        commit_end: small(&t[6], 8)?,
        reveal_end: small(&t[7], 8)?,
        jurors: set(10),
        commits: set(15),
    })
}

/// The return of decisionOf: an offset to the tuple, then 6 words and the
/// offset of the winners.
pub fn decision_read(ret: &[u8]) -> Option<Decision> {
    let t = tuple(ret, 7)?;
    Some(Decision { state: small(&t[0], 1)? as u8, appeal_end: small(&t[1], 8)? })
}

/// The `n` head words of the one dynamic tuple of `ret`.
fn tuple(ret: &[u8], n: usize) -> Option<Vec<[u8; 32]>> {
    let at = usize::try_from(small(ret.get(..32)?.try_into().ok()?, 8)?).ok()?;
    let body = ret.get(at..at.checked_add(32 * n)?)?;
    Some(body.chunks_exact(32).map(|w| w.try_into().unwrap_or([0; 32])).collect())
}

/// A word that holds an unsigned value of at most `bytes` bytes.
fn small(w: &[u8; 32], bytes: usize) -> Option<u64> {
    if w[..32 - bytes].iter().any(|b| *b != 0) {
        return None;
    }
    Some(w[32 - bytes..].iter().fold(0u64, |a, b| (a << 8) | u64::from(*b)))
}

/// The answer of queued(queueHead()) names this panel: no other is first.
pub fn first(queued_word: &[u8], jury: &[u8; 32]) -> bool {
    queued_word == jury
}
