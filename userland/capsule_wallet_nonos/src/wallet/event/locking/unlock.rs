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

//! Opening a locked window again, once the keyring names this account.

use nonos_app_skeleton::EventOutcome;

use crate::wallet::ipc::wallet_address;
use crate::wallet::state::State;

pub(super) const NO_KEYRING: &str =
    "The keyring did not answer for this account, so the wallet stays \
     locked. Try again in a moment.";

fn opened(state: &mut State) -> EventOutcome {
    state.locked = false;
    state.failure = None;
    if state.acct.address_ready {
        state.net.probe_step = 1;
        crate::wallet::shield::open::ensure(state);
    }
    EventOutcome::Repaint
}

pub fn unlock(state: &mut State) -> EventOutcome {
    if !state.acct.address_ready && !state.vault.unfinished {
        state.locked = false;
        return EventOutcome::Repaint;
    }
    /* After a restart the id names no key: the vault is opened again,
     * and recover says why when it does not open. */
    if !state.vault.stale {
        let (port, pid) = (state.vault.keyring_port, state.vault.owner_pid);
        match wallet_address(port, pid, state.vault.wallet_id) {
            Ok(addr) if addr == state.acct.address => return opened(state),
            Err(crate::wallet::ipc::ESTALE) => {
                let _ = crate::wallet::ipc::take_stale();
                super::stale::restarted(state);
                /* One of the keyring's memory alone is gone: that is said. */
                if !state.vault.stale {
                    return EventOutcome::Repaint;
                }
            }
            _ => {
                state.failure = Some(NO_KEYRING);
                return EventOutcome::Repaint;
            }
        }
    }
    if super::stale::recover(state) {
        return opened(state);
    }
    EventOutcome::Repaint
}
