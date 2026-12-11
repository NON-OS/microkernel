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
//! the refusals. No agent reaches the keyring itself: it asks the forge,
//! which runs it, and the request of the forge is held to the allowance of the agent.
//!
//! No one may SPEND yet. The keyring knows a caller only by the service name
//! it holds, and the wallets' names are ones init reserves for the wallets
//! it spawns; nothing reserves the name of a forge, so any capsule could take it
//! and pay from the allowances of an owner. SPEND gets its caller when a forge
//! capsule ships under a name init reserves for it.

use nonos_allowance::wire::{OP_ALLOW, OP_REFUSED, OP_REVOKE, OP_SPEND};

const WALLETS: [&[u8]; 3] = [b"app.nonos_wallet", b"app.nonos_wallet.1", b"app.nonos_wallet.2"];
/// Who may SPEND: no one, until the name of a forge capsule is reserved.
const SPENDERS: [&[u8]; 0] = [];

pub fn allowance_callers(op: u16) -> Option<&'static [&'static [u8]]> {
    match op {
        OP_ALLOW | OP_REVOKE => Some(&WALLETS),
        OP_SPEND => Some(&SPENDERS),
        OP_REFUSED => Some(&WALLETS),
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
