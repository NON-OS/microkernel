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

//! The held answer of FETCH 1 ESCROW: the sealed bytes an agent sent back, held
//! unopened, one at a time, for the pid that asked and its buyer_pk alone,
//! paged back and dropped once idle past ESCROW_IDLE_MS or fully served.

use alloc::vec::Vec;

use crate::ops::{EINVAL, ENOENT, EPROTO};
use crate::page::Page;

/// agent_pk and the AEAD tag: the least a sealed answer can be.
pub const SEALED_MIN: usize = 32 + 16;
/// A held escrow answer nobody pages for this long is dropped.
pub const ESCROW_IDLE_MS: u64 = 300_000;

pub struct HeldEscrow {
    pub buyer_pk: [u8; 32],
    pub pid: u32,
    pub bytes: Vec<u8>,
    /// When it was fetched or last paged, in ms.
    pub at_ms: u64,
}

impl HeldEscrow {
    /// Hold an agent answer for `pid` and `buyer_pk`, with its first page:
    /// EPROTO for one too short to be sealed or too long to page.
    pub fn hold(
        bytes: Vec<u8>,
        buyer_pk: [u8; 32],
        pid: u32,
        now: u64,
    ) -> Result<(Self, Vec<u8>), i32> {
        if bytes.len() < SEALED_MIN {
            return Err(EPROTO);
        }
        let first = Page::of(&bytes, 0).ok_or(EPROTO)?.encode();
        Ok((HeldEscrow { buyer_pk, pid, bytes, at_ms: now }, first))
    }
}

/// A page of the held answer, for its asker and key alone: None when it is
/// not theirs. Idle past ESCROW_IDLE_MS it is gone (ENOENT); once its last
/// page is served it goes too.
pub fn escrow_page(
    held: &mut Option<HeldEscrow>,
    sender: u32,
    key: &[u8; 32],
    offset: u32,
    now: u64,
) -> Option<Result<Vec<u8>, i32>> {
    let e = held.as_mut().filter(|e| e.buyer_pk == *key && e.pid == sender)?;
    if now.saturating_sub(e.at_ms) > ESCROW_IDLE_MS {
        *held = None;
        return Some(Err(ENOENT));
    }
    let Some(page) = Page::of(&e.bytes, offset) else { return Some(Err(EINVAL)) };
    e.at_ms = now;
    let end = usize::try_from(offset).ok().and_then(|o| o.checked_add(page.bytes.len()));
    if end == Some(e.bytes.len()) {
        *held = None;
    }
    Some(Ok(page.encode()))
}
