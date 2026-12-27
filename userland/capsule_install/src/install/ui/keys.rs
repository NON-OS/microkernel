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

//! The keys that do something on this screen, and nothing else: a person
//! should never have to guess what Enter does on an installer. Full screen,
//! leaving starts the desktop, and after the install only a restart is
//! offered, since nothing else runs until the machine boots its new disk.

use alloc::vec::Vec;

use nonos_brand::screen::chrome::Key;

use crate::install::event::stoppable;
use crate::install::full::active;
use crate::install::state::{Screen, State};
use crate::install::ui::screens::confirm_word::word_right;

const CHOOSE: Key = ("\u{2191}\u{2193}", "Choose");
const LOOK: Key = ("R", "Look again");
const BACK: Key = ("Esc", "Back");

/// The keys, and what must not be done meanwhile.
pub fn keys(state: &State) -> (Vec<Key<'static>>, &'static str) {
    let leave = if active() { ("Esc", "Leave to the desktop") } else { ("Esc", "Close") };
    let mut keys = Vec::new();
    let mut warning = "";
    if state.asking_off {
        keys.extend([("Enter", "Power off and wipe memory"), ("Esc", "Cancel")]);
        return (keys, "Power off?");
    }
    match state.screen {
        Screen::Welcome => {
            keys.push(("Enter", "See the proofs"));
            keys.extend(state.installed.then_some(("P", "Prepare for an update")));
            keys.push(leave);
        }
        Screen::Proofs => {
            keys.extend(state.image.is_some().then_some(("Enter", "Choose a disk")));
            keys.push(BACK);
        }
        Screen::Disks => {
            keys.extend((state.disks.len() > 1).then_some(CHOOSE));
            let target = state.selected_disk().is_some_and(|d| d.device.is_some());
            keys.extend(target.then_some(("Enter", "Continue")));
            keys.push(LOOK);
            keys.extend(state.offers_removal().then_some(("X", "Remove NØNOS")));
            keys.push(BACK);
        }
        Screen::Confirm => {
            keys.extend(state.offers_update().then_some(CHOOSE));
            if word_right(state) {
                keys.push(("Enter", starts(state)));
            } else if state.ready() {
                keys.push(("Type", "The word, to go on"));
            }
            keys.push(BACK);
        }
        Screen::Writing => {
            let left = match state.updating() {
                true => "Stop, your data stays as it is",
                false => "Stop, the disk is left with no table",
            };
            keys.extend(stoppable(state).then_some(("Esc", left)));
            warning = held(state);
        }
        Screen::Verifying => warning = held(state),
        Screen::Owner => keys.extend([("Y", "Take ownership"), ("N", "Leave the TPM as it is")]),
        Screen::Done => {
            keys.push(("Enter", "Restart now"));
            keys.extend((!active() || state.restart_refused).then_some(leave));
        }
        Screen::Failed => keys.extend([("Enter", "Choose a disk"), leave]),
    }
    (keys, warning)
}

/// While the disk is written: the Power key asks nothing, and says why.
fn held(state: &State) -> &'static str {
    if state.off_refused {
        "Power off waits until the disk is written"
    } else {
        "Do not power off"
    }
}

fn starts(state: &State) -> &'static str {
    if state.removing() {
        "Remove NØNOS"
    } else if state.updating() {
        "Update"
    } else {
        "Erase and install"
    }
}
