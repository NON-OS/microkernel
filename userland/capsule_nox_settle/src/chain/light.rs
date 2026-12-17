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

//! The mainnet head settle proves storage at, from the beacon light client
//! (nonos_beacon_light) and not from an RPC host. Each beacon host is asked
//! for its finality update; the store catches up through signed updates
//! when the update is past the committees it holds, and the newest head
//! that verifies wins, so one honest host keeps the head fresh. A host can
//! withhold or send stale data; it cannot make settle read at a header the
//! sync committee did not sign.

use alloc::vec::Vec;

use nonos_beacon_light::{
    parse_bootstrap, parse_finality, parse_updates, period, LightError, Store,
};
use nonos_settle_proto::{EIO, EPROTO};

use super::beacon_paths::{bootstrap, updates, FINALITY};
/// Rounds of updates one head may take: 256 periods, about nine months past
/// the checkpoint. An image older than that needs a newer checkpoint.
const ROUNDS: usize = 16;

/// A GET of a path on beacon host number `host`.
pub type Fetch<'a> = dyn FnMut(usize, &str) -> Result<Vec<u8>, i32> + 'a;

/// The execution block of a signed beacon head.
pub struct Head {
    pub slot: u64,
    pub number: u64,
    pub state_root: [u8; 32],
    pub timestamp: u64,
}

/// The newest head any of `hosts` beacon hosts shows signed, the store
/// bootstrapped from `checkpoint` on first use and moved forward after.
pub fn light_head(
    light: &mut Option<Store>,
    checkpoint: &[u8; 32],
    hosts: usize,
    fetch: &mut Fetch,
) -> Result<Head, i32> {
    let (mut best, mut last) = (None::<Head>, EIO);
    for host in 0..hosts {
        match head_from(light, checkpoint, host, fetch) {
            Ok(h) if best.as_ref().is_none_or(|b| h.slot > b.slot) => best = Some(h),
            Ok(_) => {}
            Err(e) => last = e,
        }
    }
    best.ok_or(last)
}

fn head_from(
    light: &mut Option<Store>,
    checkpoint: &[u8; 32],
    host: usize,
    fetch: &mut Fetch,
) -> Result<Head, i32> {
    let store = match light {
        Some(store) => store,
        None => {
            let b = parse_bootstrap(&fetch(host, &bootstrap(checkpoint))?).map_err(refused)?;
            light.insert(Store::bootstrap(checkpoint, b).map_err(refused)?)
        }
    };
    let update = parse_finality(&fetch(host, FINALITY)?).map_err(refused)?;
    for _ in 0..ROUNDS {
        let head = match store.attested(&update) {
            Ok(h) => Head {
                slot: h.beacon.slot,
                number: h.execution.block_number,
                state_root: h.execution.state_root,
                timestamp: h.execution.timestamp,
            },
            Err(LightError::Period) => {
                catch_up(store, host, fetch)?;
                continue;
            }
            Err(e) => return Err(refused(e)),
        };
        // The head is signed already; moving the finalized header forward
        // is progress, and an update no newer is the one expected error.
        match store.apply(update) {
            Ok(()) | Err(LightError::Order) => return Ok(head),
            Err(e) => return Err(refused(e)),
        }
    }
    Err(EIO)
}

/// Applies the signed updates from the period of the store on. A host that
/// moves the store nowhere is EIO, so the rounds end.
fn catch_up(store: &mut Store, host: usize, fetch: &mut Fetch) -> Result<(), i32> {
    let before = store.finalized().beacon.slot;
    for u in parse_updates(&fetch(host, &updates(period(before)))?).map_err(refused)? {
        match store.apply(u) {
            Ok(()) | Err(LightError::Order) => {}
            Err(e) => return Err(refused(e)),
        }
    }
    if store.finalized().beacon.slot == before {
        return Err(EIO);
    }
    Ok(())
}

/// Whatever check failed, the answer was not one to read at.
fn refused(_: LightError) -> i32 {
    EPROTO
}
