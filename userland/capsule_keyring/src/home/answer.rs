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

//! The two home operations (`nonos_lock::home_wire`), answered to the Linux
//! personality's run role alone: the caller is the sender the kernel names,
//! matched to the owner of that role's endpoint, whatever its body says.
//! A listing's key is had only while the screen is unlocked.

use alloc::vec::Vec;

use nonos_lock::home_wire::{parse, E_LOCKED, E_NOKEEP, OP_HOME_NEW, OP_HOME_OPEN};
use nonos_lock::wire::{E_BUSY, E_INVAL, E_NOMEM, E_WRONG, OK};

use super::seal::{open_key, seal_key, HomeError};
use super::Homes;

/// The run role of the Linux personality, which runs the programs whose
/// homes are kept (src/userspace/capsule_linux/roles.rs RUN).
pub const RUN_ROLE: &[u8] = b"app.linux.run";

/// Whether `sender_pid` may ask home op `op`: the owner of RUN_ROLE, never
/// pid 0, for the two home ops alone.
pub fn may_ask(op: u16, sender_pid: u32, owner_of: impl Fn(&[u8]) -> Option<u32>) -> bool {
    matches!(op, OP_HOME_NEW | OP_HOME_OPEN)
        && sender_pid != 0
        && owner_of(RUN_ROLE) == Some(sender_pid)
}

/// Whether `op` is refused `sender_pid` for being the run role's and no home
/// op: a process that runs a program no one verified is answered for the
/// homes it keeps, and nothing else here.
pub fn past_homes(op: u16, sender_pid: u32, owner_of: impl Fn(&[u8]) -> Option<u32>) -> bool {
    !matches!(op, OP_HOME_NEW | OP_HOME_OPEN) && owner_of(RUN_ROLE) == Some(sender_pid)
}

/// Why no key is had: the screen is locked (a master is kept and not open),
/// or this machine keeps none.
fn closed(homes: &Homes, held: bool) -> i32 {
    match (held, homes.sealed().is_some()) {
        (true, true) if homes.stuck() => E_WRONG,
        (true, true) => E_LOCKED,
        _ => E_NOKEEP,
    }
}

/// The status and body of op `op` on `payload` at `now_ms`, with `fresh`
/// drawing a new key and nonce. A new home is keyed only while the shell is
/// heard from (Homes::heard_lately); opens are held to OPENS a window.
pub fn answer(
    homes: &mut Homes,
    held: bool,
    op: u16,
    payload: &[u8],
    now_ms: i64,
    fresh: &mut dyn FnMut() -> Option<[u8; 44]>,
) -> (i32, Vec<u8>) {
    let Some((listing, rest)) = parse(payload) else {
        return (E_INVAL, Vec::new());
    };
    if homes.master().is_none() {
        return (closed(homes, held), Vec::new());
    }
    match op {
        OP_HOME_NEW if rest.is_empty() && !homes.heard_lately(now_ms) => (E_LOCKED, Vec::new()),
        // Its master is not yet in a blob on the disk: a key made now would
        // be lost with it.
        OP_HOME_NEW if rest.is_empty() && !homes.on_disk() => (E_BUSY, Vec::new()),
        OP_HOME_OPEN if !rest.is_empty() && !homes.take_open(now_ms) => (E_BUSY, Vec::new()),
        _ => keyed(homes, op, listing, rest, fresh),
    }
}

fn keyed(
    homes: &Homes,
    op: u16,
    listing: &[u8],
    rest: &[u8],
    fresh: &mut dyn FnMut() -> Option<[u8; 44]>,
) -> (i32, Vec<u8>) {
    let Some(master) = homes.master() else { return (E_LOCKED, Vec::new()) };
    match op {
        OP_HOME_NEW if rest.is_empty() => {
            let Some(mut bytes) = fresh() else { return (E_NOMEM, Vec::new()) };
            let (mut key, mut nonce) = ([0u8; 32], [0u8; 12]);
            key.copy_from_slice(&bytes[..32]);
            nonce.copy_from_slice(&bytes[32..]);
            nonos_lock::wipe::secure_zero(&mut bytes);
            let out = match seal_key(master, listing, &key, &nonce) {
                Ok(sealed) => {
                    let mut body = Vec::with_capacity(32 + sealed.len());
                    body.extend_from_slice(&key);
                    body.extend_from_slice(&sealed);
                    (OK, body)
                }
                Err(_) => (E_NOMEM, Vec::new()),
            };
            nonos_lock::wipe::secure_zero(&mut key);
            nonos_lock::wipe::secure_zero(&mut nonce);
            out
        }
        OP_HOME_OPEN if !rest.is_empty() => match open_key(master, listing, rest) {
            Ok(mut key) => {
                let body = key.to_vec();
                nonos_lock::wipe::secure_zero(&mut key);
                (OK, body)
            }
            Err(HomeError::Wrong | HomeError::NotMade) => (E_WRONG, Vec::new()),
        },
        _ => (E_INVAL, Vec::new()),
    }
}
