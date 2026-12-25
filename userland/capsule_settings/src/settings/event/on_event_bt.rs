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

//! The keys of the Bluetooth page, which keeps its own: arrows walk the
//! device list, letters scan, pair and forget, digits type a passkey. What
//! each key asks is decided in `crate::bluetooth::panel::act`.

use nonos_app_skeleton::EventOutcome;
use nonos_policy_proto::Field;

use crate::bluetooth::panel::key::BtKey;
use crate::bluetooth::panel::{act, bt_key, Step};
use crate::bluetooth::run;
use crate::settings::state::State;
use crate::settings::ui::live_bt::radio_off;

use super::commit_bool::commit_bool;
use super::next_section::{next_section, prev_section};

pub(super) fn on_event_bt(state: &mut State, code: u32) -> EventOutcome {
    let Some(key) = bt_key(code) else { return EventOutcome::Idle };
    // B: the same switch the row's toggle flips, through the same store
    // write, so the key and the click cannot disagree.
    if key == BtKey::Radio {
        commit_bool(state, Field::BluetoothRadio, radio_off(state));
        return EventOutcome::Repaint;
    }
    // With the switch off the radio is down: a scan or a pairing asked
    // then would be told yes and never happen.
    if matches!(key, BtKey::Scan | BtKey::Pair) && radio_off(state) {
        state.bt.notice = Some(SWITCHED_OFF);
        return EventOutcome::Repaint;
    }
    match act(&mut state.bt, key) {
        Step::Close => return EventOutcome::Close,
        Step::NextSection => next_section(state),
        Step::PrevSection => prev_section(state),
        Step::Ask(req) => run(&mut state.bt, req),
        Step::Shown => {}
        Step::Nothing => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}

/// A click on a device highlights it, as the arrows do; F then forgets it.
pub(super) fn pick_device(state: &mut State, i: usize) -> EventOutcome {
    state.bt.cursor = i;
    EventOutcome::Repaint
}

/// Said for S or P while the Bluetooth switch is off.
pub const SWITCHED_OFF: &str = "Bluetooth is off. Turn it on first";
