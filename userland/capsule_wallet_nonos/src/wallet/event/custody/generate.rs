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
//! Making a wallet: the press that begins it or goes on with it, and one
//! ask of the keyring per tick (making.rs).

use nonos_app_skeleton::EventOutcome;

use super::making::{Maker, Making, Next, QUIET, STOPPED};
use crate::wallet::ipc::{forget_key, generate_wallet_hd, wallet_address};
use crate::wallet::state::State;

/// The keyring, its words written straight into the Zeroizing backup buffer.
struct Keyring<'a> {
    port: u32,
    owner: u32,
    words: &'a mut [u16; 24],
    count: &'a mut u8,
}

impl Maker for Keyring<'_> {
    fn ask(&mut self, ticket: u64) -> Result<u32, i32> {
        let (id, count) = generate_wallet_hd(self.port, self.owner, ticket, self.words)?;
        *self.count = count;
        Ok(id)
    }

    fn address(&mut self, id: u32) -> Result<[u8; 20], i32> {
        wallet_address(self.port, self.owner, id)
    }

    fn forget(&mut self, id: u32) -> bool {
        forget_key(self.port, self.owner, id).is_ok()
    }
}

/// Begin a wallet, or go on with the one on its way.
pub fn generate(state: &mut State) -> EventOutcome {
    let now = nonos_libc::mk_uptime_ms();
    match state.vault.making.as_mut() {
        Some(making) if making.running => return EventOutcome::Idle,
        Some(making) => making.resume(now),
        /* The uptime names the request: it only ever goes up, and one
         * window begins no two in a millisecond. */
        None => state.vault.making = Some(Making::new(now.max(0) as u64, now)),
    }
    state.failure = None;
    state.status = b"making the words";
    EventOutcome::Repaint
}

/// Stop asking. What the keyring may have made stays under the ticket.
pub fn stop(state: &mut State) -> EventOutcome {
    if let Some(making) = state.vault.making.as_mut().filter(|m| m.running) {
        making.running = false;
        state.failure = Some(STOPPED);
    }
    EventOutcome::Repaint
}

/// One ask, on a tick. Some when a wallet is being made: whether to draw.
pub fn tick(state: &mut State) -> Option<bool> {
    let mut making = state.vault.making.filter(|m| m.running)?;
    let custody = &mut state.custody;
    let next = making.step(&mut Keyring {
        port: state.vault.keyring_port,
        owner: state.vault.owner_pid,
        words: &mut custody.backup_words,
        count: &mut custody.backup_count,
    });
    let seconds = nonos_libc::mk_uptime_ms().saturating_sub(making.since) / 1000;
    let seconds = u32::try_from(seconds).unwrap_or(0);
    let turned = seconds != making.seconds;
    making.seconds = seconds;
    state.vault.making = Some(making);
    match next {
        Next::Again => return Some(turned),
        Next::Made { id, address } => super::unfinished::made(state, id, address),
        Next::Quiet => ended(state, QUIET),
        Next::Refused(code) => {
            let said = super::keyring_says::refusal(
                code,
                b"the keyring could not draw entropy for a new wallet",
            );
            ended(state, core::str::from_utf8(said).unwrap_or(""));
        }
        Next::Unnamed(gone) => {
            let said = super::keyring_says::unnamed(gone);
            ended(state, core::str::from_utf8(said).unwrap_or(""));
        }
    }
    Some(true)
}

/// Not made now: no word stays in this window, the reason is on screen, and
/// the ticket stays, so the next press goes on with the same request.
fn ended(state: &mut State, why: &'static str) {
    super::backup::wipe_backup(state);
    if let Some(m) = state.vault.making.as_mut() {
        m.running = false;
    }
    state.status = b"";
    state.failure = Some(why);
}
