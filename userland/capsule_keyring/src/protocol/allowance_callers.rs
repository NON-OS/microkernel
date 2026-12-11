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
//! Who may reach agent allowances. The wallet of an owner sets them and reads
//! the refusals; the forge, which runs the agents, asks for their payments
//! and reads the refusals too. No agent reaches the keyring itself: it asks
//! the forge, and the request of the forge is held to the allowance of the agent.

use nonos_allowance::wire::{OP_ALLOW, OP_REFUSED, OP_SPEND};

const WALLETS: [&[u8]; 3] = [b"app.nonos_wallet", b"app.nonos_wallet.1", b"app.nonos_wallet.2"];
const FORGE: &[u8] = b"app.forge";
const READERS: [&[u8]; 4] = [WALLETS[0], WALLETS[1], WALLETS[2], FORGE];

pub fn allowance_callers(op: u16) -> Option<&'static [&'static [u8]]> {
    match op {
        OP_ALLOW => Some(&WALLETS),
        OP_SPEND => Some(&[FORGE]),
        OP_REFUSED => Some(&READERS),
        _ => None,
    }
}

/// Whether `sender_pid` may ask allowance op `op`; false for any other op
/// and for pid 0.
pub fn allowance_may_ask(
    op: u16,
    sender_pid: u32,
    owner_of: impl Fn(&[u8]) -> Option<u32>,
) -> bool {
    match allowance_callers(op) {
        None => false,
        Some(names) => sender_pid != 0 && names.iter().any(|n| owner_of(n) == Some(sender_pid)),
    }
}
