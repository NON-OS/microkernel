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

//! A name that is no command but names one of the desktop's apps opens it,
//! through the desktop shell's one launch path (OP_LAUNCH), the path the
//! world's front door takes, and the shell's own words are the answer.
//! `calculator` opens Calculator; `image-viewer` opens Image Viewer. A tool
//! is left alone: the desktop would hand it back here to run.

use alloc::vec::Vec;

use crate::term::state::State;
use crate::world::rooms::call;

/// The label `verb` names, compared without case, spaces, `-` or `_`.
fn named(verb: &[u8]) -> Option<Vec<u8>> {
    let fold = |s: &[u8]| -> Vec<u8> {
        s.iter().filter(|b| !matches!(b, b' ' | b'-' | b'_')).map(u8::to_ascii_lowercase).collect()
    };
    let want = fold(verb);
    let rooms = call::list().ok()?;
    rooms.into_iter().find(|r| r.kind != 2 && fold(&r.label) == want).map(|r| r.label)
}

/// Some(opened) when `verb` alone names an app, None when it names none.
pub fn open(state: &mut State, verb: &[u8], rest: &[&[u8]]) -> Option<bool> {
    let label = rest.is_empty().then(|| named(verb)).flatten()?;
    Some(match call::launch(&label) {
        Ok((true, words)) => {
            state.scrollback.push_line(&words);
            true
        }
        Ok((false, words)) => {
            state.scrollback.push_error(&words);
            false
        }
        Err(why) => {
            state.scrollback.push_error(why.as_bytes());
            false
        }
    })
}
