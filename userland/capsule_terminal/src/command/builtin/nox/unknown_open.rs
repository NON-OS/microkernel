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

//! A name that is no command but names one of the apps of the desktop opens it,
//! through the one launch path of the desktop shell (OP_LAUNCH), the path the
//! the front door of the world takes, and the words of the shell are the answer.
//! `calculator` opens Calculator; `image-viewer` opens Image Viewer. A tool
//! is left alone: the desktop would hand it back here to run.

use nonos_app_skeleton::log_line::say;

use super::open_name::{named, outcome, unlisted, unnamed};
use crate::term::state::State;
use crate::world::rooms::call;

/// Some(opened) when `verb` alone names an app, None when it names none.
/// Each attempt leaves a `[TERM-OPEN]` line in the kernel log (open_name.rs).
pub fn open(state: &mut State, verb: &[u8], rest: &[&[u8]]) -> Option<bool> {
    if !rest.is_empty() {
        return None;
    }
    let rooms = match call::list() {
        Ok(rooms) => rooms,
        Err(why) => {
            let _ = say(&unlisted(why.as_bytes()));
            return None;
        }
    };
    let Some(label) = named(verb, rooms.iter().map(|r| (r.kind, r.label.as_slice()))) else {
        let _ = say(&unnamed(rooms.len()));
        return None;
    };
    let (opened, words) = match call::launch(label) {
        Ok((opened, words)) => (opened, words),
        Err(why) => (false, why.as_bytes().to_vec()),
    };
    let _ = say(&outcome(label, opened, &words));
    if opened {
        state.scrollback.push_line(&words);
    } else {
        state.scrollback.push_error(&words);
    }
    Some(opened)
}
