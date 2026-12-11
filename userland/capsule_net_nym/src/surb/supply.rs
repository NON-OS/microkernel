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

//! `build_supply`: `count` reply blocks, each on its own route home with fresh delays,
//! serialized, with each key remembered.

use alloc::vec::Vec;

use super::build::build_surb;
use super::bytes::surb_bytes;
use super::keys::remember;
use crate::crypto::random::fill_random;
use crate::mixnet::{route_home, seal::hop_delays_for};
use crate::sphinx::constants::DESTINATION_ADDRESS_LENGTH;

/// Build `count` reply blocks, to travel with a request or as a top up.
///
/// How many a request carries is the budget to decide (`budget.rs`): the
/// far end holds a reserve of them it will not spend, and every block past
/// what it will spend is a kilobyte sent for nothing.
///
/// Each block gets its own route, so the far end cannot tell from two blocks
/// that they lead to the same place. The keys are kept here because a reply
/// arrives sealed under one of them and there is nothing in the packet that
/// says which; matching is by trying the keys held here. Each key is kept
/// for `owner`, the serial of the session the blocks are built for, so a
/// reply on one reaches that session alone.
pub fn build_supply(
    gateway_identity: &[u8; 32],
    our_identity: &[u8; DESTINATION_ADDRESS_LENGTH],
    count: usize,
    owner: u64,
) -> Option<Vec<Vec<u8>>> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let mut seed = [0u8; 32];
        fill_random(&mut seed).ok()?;
        let home = route_home(&seed, gateway_identity)?;
        let delays = hop_delays_for(home.len())?;
        let surb = build_surb(&home, &delays, our_identity).ok()?;
        out.push(surb_bytes(&surb));
        remember(surb.key, owner);
    }
    Some(out)
}
