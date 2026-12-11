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

//! Moving the wallet between its networks: Ethereum mainnet and Sepolia, and
//! Local dev chain in a `dev-chain` build.
//!
//! The address is the same on each, so nothing about the account changes.
//! Every figure read from the old network is dropped at once, so no balance,
//! nonce or fee from one chain is ever shown or signed against on the other,
//! and the link is checked again, since the new network is another host.

use super::State;

pub use super::forget_live::forget_live;

/* Said when a switch would leave something going out on the old network. */
pub const SWITCH_BUSY: &str = "A payment or a shield job is under way on this network. \
     Let it finish, then change the network.";

/* Ok(false) when the network picked is already this one. A broadcast or a
 * shield job under way holds the network: its answer belongs to the old
 * one, so the switch waits for it rather than leave it half followed. */
pub fn switch_network(state: &mut State, sepolia: bool) -> Result<bool, &'static str> {
    switch_to(state, u8::from(sepolia))
}

/* As `switch_network`, to the network at `at` in chain::NETWORKS. A place
 * past the table is no network, and changes nothing. */
pub fn switch_to(state: &mut State, at: u8) -> Result<bool, &'static str> {
    if crate::wallet::chain::picked() == at || usize::from(at) >= crate::wallet::chain::COUNT {
        return Ok(false);
    }
    let sending = matches!(state.action, Some(crate::wallet::act::Action::Broadcast { .. }));
    if sending || state.shield_ui.waiting.is_some() {
        return Err(SWITCH_BUSY);
    }
    let waiting = state.meter.purchase.as_deref().map(|p| (p.reading.is_some(), p.read.is_ok()));
    if crate::wallet::order::network_said::on_switch(waiting)? {
        state.meter.purchase = None;
    }
    crate::wallet::chain::pick_at(at);
    /* Kept, so the next boot opens on this network, on a boot that keeps
     * anything. Only mainnet (0) or Sepolia (1) is kept: Local dev chain
     * answers only while the boot lane forwards it. */
    if at < 2 && crate::wallet::vault::persistent() {
        let _ = crate::wallet::vault::remember_network(at == 1);
    }
    forget_live(state);
    /* The shield runs on one network: its store is closed on leaving it, and
     * opened at once on arriving where it runs, so its address is ready. */
    crate::wallet::shield::open::forget_network(state);
    if crate::wallet::chain::current().shield {
        crate::wallet::shield::open::ensure(state);
    } else {
        state.acct.receive_private = false;
    }
    Ok(true)
}
