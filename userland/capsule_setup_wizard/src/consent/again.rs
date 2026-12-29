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

//! Asking again, on a boot that kept its answers, when the kept consent no
//! longer proves itself: the machine key it was made under is bound to the
//! firmware and the boot media, so an installed disk refuses the token made
//! on the stick it was installed from. Only the person grants it again, on
//! the one screen that asks, and the token made then is kept on this disk.

use nonos_libc::{mk_local_consent_grant, slice::bytes::debug_line};
use nonos_policy_proto::setup_record::CONSENT_PATH;

use crate::keep::sure::Sure;
use crate::server::step::Outcome;

/// What a key on the asking screen does: `None` keeps the screen, `Some`
/// ends it, granting only for Enter on "Also software installed here".
pub fn decide(outcome: &Outcome, sel: u8) -> Option<bool> {
    match outcome {
        Outcome::Advance => Some(sel == 1),
        Outcome::Back => Some(false),
        _ => None,
    }
}

/// Grant the token made on this boot, or leave the machine running only
/// NONOS software, and say which. Some: the token to keep on this disk,
/// which the screen that asked waits on (server/ask.rs), from `now`.
pub fn again(allow: bool, now: u64) -> Option<Sure> {
    if !allow {
        say(b"[SETUP] consent not given again: this machine runs only NONOS software\n");
        return None;
    }
    let Ok(Some(token)) = mk_local_consent_grant() else {
        say(
            b"[SETUP] consent given again for this boot only: this machine has no key to keep it\n",
        );
        return None;
    };
    Some(Sure::new(CONSENT_PATH, &token, now))
}

/// Say how keeping the token given again ended.
pub fn kept(kept: bool) {
    if kept {
        say(b"[SETUP] consent given again and kept on this disk\n");
    } else {
        say(b"[SETUP] consent given again was not kept on disk: it holds for this boot only\n");
    }
}

fn say(line: &[u8]) {
    let _ = debug_line(line);
}
