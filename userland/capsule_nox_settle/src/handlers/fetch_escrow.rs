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

//! FETCH 1 ESCROW: one POST of the request, less
//! its url, to the release's https endpoint; the sealed answer held unopened,
//! one at a time, for the pid that asked, keyed by its buyer_pk, paged back.
//! Settle checks only that it can hold a key and a tag, at most MAX_RELEASE;
//! the holding and paging rules are settle_proto escrow_held, tested there.

use alloc::vec::Vec;

use nonos_libc::mk_time_millis;
use nonos_nox_config::Chain;
use nonos_settle_proto::{https_target, Escrow, HeldEscrow, EINVAL, MAX_RELEASE};

use crate::net::post_to;
use crate::settle::Settle;

pub fn escrow(s: &mut Settle, sender: u32, e: &Escrow) -> Result<Vec<u8>, i32> {
    Chain::from_id(e.chain_id).ok_or(EINVAL)?;
    let (host, path) = https_target(&e.url).ok_or(EINVAL)?;
    let bytes = post_to(host, path, &e.agent_body().ok_or(EINVAL)?, MAX_RELEASE)?;
    let (held, first) = HeldEscrow::hold(bytes, e.buyer_pk, sender, now_ms())?;
    s.escrow = Some(held);
    Ok(first)
}

/// A page of the held escrow answer (settle_proto escrow_page).
pub fn escrow_page(
    s: &mut Settle,
    sender: u32,
    key: &[u8; 32],
    offset: u32,
) -> Option<Result<Vec<u8>, i32>> {
    nonos_settle_proto::escrow_page(&mut s.escrow, sender, key, offset, now_ms())
}

fn now_ms() -> u64 {
    mk_time_millis().max(0) as u64
}
