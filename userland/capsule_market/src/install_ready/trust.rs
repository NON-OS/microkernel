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

//! The two gates a catalogue key used to hold alone. An index the operator
//! signed passes gate 0 by that signature and gate 3 by the validation the
//! operator wrote. An index only its publisher signed passes them from the
//! chain: gate 0 when the registry row of the release is proven to hold it,
//! gate 3 when bonded machines reproduced its package from the anchored
//! source. Neither needs a key but the publisher one.

use nonos_market_proto::Rebuilt;
use nonos_marketplace_abi::{CapsuleRelease, Keccak, MarketplaceEntry, ValidationStatus};

use crate::work::{OnChain, WorkCache};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Trust {
    pub index: bool,
    pub validated: bool,
}

impl Trust {
    pub fn signed(signed: bool, release: &CapsuleRelease) -> Self {
        Trust { index: signed, validated: release.validation.status == ValidationStatus::Validated }
    }
}

/// The chain asked, or else the chain the listing is sold on.
pub fn trust(
    k: &impl Keccak,
    work: &mut WorkCache,
    signed: bool,
    entry: &MarketplaceEntry,
    release: &CapsuleRelease,
    chain: Option<u64>,
    now: u64,
) -> Trust {
    if signed {
        return Trust::signed(true, release);
    }
    let on = chain.unwrap_or(entry.token.chain_id);
    // Both reads are queued at once, so a fresh listing is ready in one round.
    let index = work.on_chain(k, entry, release, on, now) == OnChain::Listed;
    let rebuilt = work.rebuilt_release(release, on, now);
    Trust { index, validated: index && rebuilt == Rebuilt::Reproduced }
}
