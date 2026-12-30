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

//! Each op to its answer: the quick ones at once, the long ones on the
//! worker. Only the request of a wallet window reaches here (service.rs).
//! Every build serves the depth 26 pool; the ops of the older pool on
//! Sepolia (dispatch_older.rs) are refused by a release.

use nonos_nox_config::SEPOLIA_SHIELD;
use shield_wire::*;

use crate::answers::{answer, borrowed, job, now, owned, refused};
use crate::dispatch_older::{of_the_older_pool, older};
use crate::secret::opening;
use crate::{jobs, ops};

pub(crate) const NOT_IN_A_RELEASE: &str =
    "This system pays through the shielded pool on Ethereum mainnet. The older pool on Sepolia \
     is not part of it.";

pub(crate) fn dispatch(op: u16, body: &str) -> (i32, String) {
    // The prover's pool, before any work of the wallet's (pool.rs).
    crate::pool::ready();
    let fields: Vec<&str> = if body.is_empty() { Vec::new() } else { body.split('\n').collect() };
    match op {
        OP_LOCK => now(ops::lock()),
        OP_CANCEL => now(ops::cancel()),
        OP_RESULT => answer(STATUS_OK, &jobs::result()),
        OP_POOL_ADDRESS => now(opening(owned(&fields), ops::pool_address)()),
        OP_POOL_OPEN => now(opening(owned(&fields), ops::pool_open)()),
        OP_POOL_STATE => now(ops::pool_state()),
        OP_POOL_RECEIVED => now(ops::pool_received()),
        OP_POOL_SYNC => job("pool sync", ops::pool_sync),
        OP_POOL_DEPOSIT => {
            let f = owned(&fields);
            job("pool deposit", move || ops::pool_deposit(&borrowed(&f)))
        }
        OP_POOL_SPEND => {
            let f = owned(&fields);
            job("pool prove", move || ops::pool_spend(&borrowed(&f)))
        }
        OP_POOL_OWED => {
            let f = owned(&fields);
            job("pool owed", move || ops::pool_owed(&borrowed(&f)))
        }
        OP_POOL_CLAIM => {
            let f = owned(&fields);
            job("pool claim", move || ops::pool_claim(&borrowed(&f)))
        }
        OP_POOL_CALL => now(ops::pool_call(&fields)),
        _ if !of_the_older_pool(op) => (STATUS_MALFORMED, String::new()),
        _ if SEPOLIA_SHIELD => older(op, &fields),
        _ => refused(NOT_IN_A_RELEASE),
    }
}

#[cfg(test)]
#[path = "dispatch_test.rs"]
mod tests;
