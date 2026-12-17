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

//! What settle keeps between calls: its RPC hosts, which config contracts
//! passed the start checks, and the one verified release and the one sealed
//! escrow answer FETCH pages from.

use alloc::vec::Vec;

use nonos_beacon_light::Store;

use crate::chain::Live;
use crate::listing::Cursors;
use crate::net::Rpc;

pub struct Held {
    pub release_hash: [u8; 32],
    pub bytes: Vec<u8>,
}

pub struct Settle {
    pub rpc: Rpc,
    pub live: Live,
    pub held: Option<Held>,
    /// The one escrow answer held, sealed, for the pid that asked (v1.4.24).
    pub escrow: Option<nonos_settle_proto::HeldEscrow>,
    /// LISTING's per-chain cursors over the registry's logs.
    pub cursors: Cursors,
    /// DELIVERED's per-chain reading of the escrow's Delivered logs.
    pub delivered: alloc::vec::Vec<nonos_settle_proto::DeliveredKeys>,
    /// The mainnet beacon light client, bootstrapped on first use.
    pub light: Option<Store>,
}

impl Settle {
    /// Settle as it starts: every contract is checked once now. One a check
    /// could not reach is checked again when it is first used.
    pub fn start() -> Settle {
        let (rpc, live, cursors) = (Rpc::new(), Live::new(), Cursors::default());
        let delivered = alloc::vec::Vec::new();
        Settle { rpc, live, held: None, escrow: None, cursors, delivered, light: None }
    }
}
