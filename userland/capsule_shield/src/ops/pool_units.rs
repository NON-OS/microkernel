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

//! What the chain was asked about the pool beside its logs: the unit of
//! each asset (the base units of the asset in one unit of the pool, fixed
//! by the pool at the first payment) and the stake at the EntryPoint.

use std::sync::Mutex;

use shield_pool_wallet::{stake, unit, Chain};

static UNITS: Mutex<Vec<([u8; 20], u128)>> = Mutex::new(Vec::new());
static STAKE: Mutex<Option<u128>> = Mutex::new(None);

/// The unit of `asset` if it was asked before.
pub(super) fn known(asset: &[u8; 20]) -> Option<u128> {
    UNITS.lock().ok()?.iter().find(|(a, _)| a == asset).map(|(_, u)| *u)
}

/// The unit of `asset`, asked of the pool once for a sitting.
pub(super) fn of(chain: &mut dyn Chain, pool: &[u8; 20], asset: &[u8; 20]) -> Result<u128, String> {
    if let Some(u) = known(asset) {
        return Ok(u);
    }
    let u = unit(chain, pool, asset).map_err(|stop| stop.to_string())?;
    if let Ok(mut units) = UNITS.lock() {
        units.push((*asset, u));
    }
    Ok(u)
}

/// Ask the EntryPoint for the stake of `pool`; a node that does not
/// answer leaves the last answer standing.
pub(super) fn read_stake(chain: &mut dyn Chain, pool: &[u8; 20]) {
    if let (Ok(wei), Ok(mut kept)) = (stake(chain, pool), STAKE.lock()) {
        *kept = Some(wei);
    }
}

/// The wei staked for the pool when it was last asked.
pub(super) fn staked() -> Option<u128> {
    *STAKE.lock().ok()?
}

pub(super) fn clear() {
    if let Ok(mut units) = UNITS.lock() {
        units.clear();
    }
    if let Ok(mut kept) = STAKE.lock() {
        *kept = None;
    }
}
