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

//! `scene <request line>`, on a development image built with scene-direct:
//! the line goes to the desktop shell whole (OP_SCENE), which places an app
//! window to an exact rectangle for a composed screenshot, and its answer is
//! printed. `scene place Image Viewer 0 28 960 1052` places the topmost
//! window of Image Viewer at (0, 28), 960 by 1052.

use alloc::format;
use alloc::vec::Vec;

use crate::term::state::State;
use crate::world::rooms::call;

const USAGE: &[u8] = b"usage: scene place <app> <x> <y> <width> <height>";
// The errnos the desktop shell answers a scene line with.
const E_PERM: i32 = -1;
const E_NOENT: i32 = -2;
const E_INVAL: i32 = -22;

/// Send `args`, joined by single spaces, and print what the shell answered.
pub fn run(state: &mut State, args: &[&[u8]]) {
    if args.is_empty() {
        state.scrollback.push_error(USAGE);
        return;
    }
    let line = args.join(&b' ');
    match call::scene(&line) {
        Ok(0) => state.scrollback.push_line(b"scene: placed"),
        Ok(status) => state.scrollback.push_error(&said(status)),
        Err(why) => state.scrollback.push_error(why.as_bytes()),
    }
}

fn said(status: i32) -> Vec<u8> {
    let words = match status {
        E_PERM => "scene: the desktop shell answers only a Terminal window on its desktop",
        E_INVAL => {
            "scene: the line does not read; usage: scene place <app> <x> <y> <width> <height>"
        }
        E_NOENT => "scene: that app has no window open to place",
        _ => return format!("scene: refused with status {status}").into_bytes(),
    };
    words.as_bytes().to_vec()
}
