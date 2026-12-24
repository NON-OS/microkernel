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

use super::super::model::State;
use super::answer::{hand_off, refuse_while_out};
use super::pass::clear_passphrase;
use super::pass_words::{say_pass, OPENED};
use super::pending::{Pending, Work};
use super::radio::radio_on;
use super::refusal::{join_refusal, scan_refusal};
use super::secret::Secret;
use super::worker_msg::Ask;
use nonos_libc::mk_time_millis;

/// Begin a join of the highlighted network. A secured network first opens
/// the passphrase editor; the second call (or an open network on the first)
/// asks for the join, which a tick runs (`join_now`) once the panel has
/// said "Joining". The passphrase stays in its buffer until then.
pub fn connect_selected(state: &mut State) {
    if refuse_while_out(state) {
        return;
    }
    let on_row = state.wifi_cursor < state.wifi_network_count;
    let (on, off, driver) =
        (radio_on(state), state.wifi_diag.radio_switch_off, state.wifi.driver.is_some());
    if let Some(why) = join_refusal(on, off, driver, on_row) {
        state.wifi.notice = Some(why);
        return;
    }
    let net = state.wifi_networks[state.wifi_cursor];
    if net.secured && !state.wifi_pass.active {
        // A join still waiting would run with the buffer this clears.
        if state.wifi.pending.work() == Some(Work::Join) {
            state.wifi.pending = Pending::Idle;
        }
        clear_passphrase(state);
        state.wifi_pass.active = true;
        say_pass(OPENED);
        return;
    }
    state.wifi.notice = None;
    state.wifi_pass.active = false;
    state.wifi.join_net = net;
    state.wifi.pending = Pending::ask(Work::Join, mk_time_millis());
}

/// Hand the join asked for to the worker (`state/wifi/worker.rs`): association and
/// the four-way handshake answer only when done, a few seconds or more. The
/// passphrase moves into the request, which wipes it when dropped, and the
/// panel's buffer is wiped now; remembering, when asked for, happens on the
/// worker while it still holds the passphrase.
pub fn join_now(state: &mut State) {
    let net = state.wifi.join_net;
    let pass = Secret::new(state.wifi_pass.text.as_slice());
    clear_passphrase(state);
    let (on, off) = (radio_on(state), state.wifi_diag.radio_switch_off);
    let Some(driver) = state.wifi.driver.filter(|_| on && !off) else {
        // A switch went off since C: say which. A driver gone says so on
        // its own row, and the join's answer keeps its line.
        if let Some(why) = scan_refusal(on, off) {
            state.wifi.notice = Some(why);
        }
        return;
    };
    let remember = state.wifi.remember;
    hand_off(state, Work::Join, Ask::Join { driver, net, pass, remember });
}
