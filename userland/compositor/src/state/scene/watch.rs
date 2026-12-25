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

//! What the compositor sees a window do that the person should be told of,
//! kept on its layer: the size it asked for, whether it has drawn anything,
//! since when it has been up, and the notes its frame shows now
//! (frame_pacer/window_note.rs). Only a window the window manager placed
//! (a keyed layer) is watched: the desktop's own layers are not windows.
//! Pure: compositor_proofs holds it.

/// It asked to be bigger than the screen; it is shown cut to the screen.
pub const HUGE: u8 = 1;
/// It has drawn nothing since it was placed; a plain panel stands in.
pub const BLANK: u8 = 2;
/// It sends damage faster than frames are composed (state/flood.rs).
pub const FLOOD: u8 = 4;

/// How long a window may stay undrawn before its frame says so: long enough
/// for an app that paints its first frame on start (the runner does, in
/// runner/prime_frame.rs), short enough that a person who clicked an empty
/// place is told why nothing happens.
pub const BLANK_MS: i64 = 3000;

/// How far past the screen an asked size may go before it is called too
/// big: the window manager's display size can differ from the
/// compositor's by an edge, and a window just maximised there is not huge.
pub const EDGE_SLACK: u32 = 64;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Watch {
    /// The width and height its owner asked for, before the cut to the
    /// screen.
    pub asked: (u32, u32),
    /// Its surface was drawn: a damage commit, a present or content.
    pub drawn: bool,
    /// When it was first looked at undrawn (uptime ms); 0 until then.
    pub since: i64,
    /// The notes its frame shows now: HUGE, BLANK and FLOOD.
    pub notes: u8,
}

impl Watch {
    /// What a resubmit keeps: the same surface keeps whether it drew and
    /// since when; a new surface (a resize to another buffer) starts again,
    /// so a window that never draws the buffer it resized to is told of too.
    pub fn carried(was: Watch, asked: (u32, u32), same_surface: bool) -> Watch {
        if same_surface {
            Watch { asked, ..was }
        } else {
            Watch { asked, ..Watch::default() }
        }
    }

    /// The notes due on a `canvas` at `now`, `flooding` from state/flood.rs.
    pub fn due(&self, canvas: (u32, u32), now: i64, flooding: bool) -> u8 {
        let mut notes = 0;
        if huge(self.asked, canvas) {
            notes |= HUGE;
        }
        if !self.drawn && self.since != 0 && now.saturating_sub(self.since) >= BLANK_MS {
            notes |= BLANK;
        }
        if flooding {
            notes |= FLOOD;
        }
        notes
    }
}

/// Whether `asked` is bigger than `canvas` past the edge slack.
pub fn huge(asked: (u32, u32), canvas: (u32, u32)) -> bool {
    asked.0 > canvas.0.saturating_add(EDGE_SLACK) || asked.1 > canvas.1.saturating_add(EDGE_SLACK)
}
