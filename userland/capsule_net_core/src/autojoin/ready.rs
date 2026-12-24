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

//! Whether a pass may try at all: this boot keeps state, the Wi-Fi switch is
//! not off, and a driver that can join is up with no link yet. A driver that
//! cannot join ends the passes before the saved list is opened, so no
//! passphrase is unsealed for it.

use nonos_policy_proto::Field;
use nonos_wifi_client::{find, Driver, DriverStage};

use super::machine::{Step, CALL_MS};
use super::wifi_state::{of, set, NO_CARD};

/// The driver to join with, or the step the pass ends on.
pub(super) fn ready() -> Result<Driver, Step> {
    // First, as the one look that asks no other capsule: with no card the
    // pass ends here.
    let Some(driver) = find() else {
        set(NO_CARD);
        return Err(Step::NoCard);
    };
    let Some(policy) = nonos_policy_client::lookup() else { return Err(Step::NotYet) };
    let get = |f| nonos_policy_client::get_bool_within(policy, f, CALL_MS);
    let setting_off = get(Field::WifiRadio) == Some(false);
    if setting_off {
        set_state(of(true, true, false, None));
    }
    if get(Field::Persistent) != Some(true) || setting_off {
        return Err(Step::NotYet);
    }
    if !driver.joins() {
        set(NO_CARD);
        return Err(Step::Done);
    }
    let (stage, switch_off) = match driver.stage_and_switch_within(CALL_MS) {
        Some((stage, switch)) => (Some(stage), switch == Some(true)),
        None => (None, false),
    };
    /* The card's own switch: nothing can be joined until it is turned on. */
    if switch_off {
        set_state(of(true, false, true, None));
        return Err(Step::NotYet);
    }
    match stage {
        Some(DriverStage::Ready) => {}
        // No firmware it could ever run: a card it has no air path for, or a
        // firmware package missing or not the pinned files. None of it
        // changes before the next boot.
        Some(
            DriverStage::NoAirPath | DriverStage::PackageMissing | DriverStage::PackageMismatch,
        ) => {
            set(NO_CARD);
            return Err(Step::Done);
        }
        _ => return Err(Step::NotYet),
    }
    let joined = driver.link_within(CALL_MS).is_some_and(|l| l.associated);
    set_state(of(true, false, false, Some(joined)));
    if joined {
        return Err(Step::Done);
    }
    Ok(driver)
}

fn set_state(state: Option<u8>) {
    if let Some(s) = state {
        set(s);
    }
}
