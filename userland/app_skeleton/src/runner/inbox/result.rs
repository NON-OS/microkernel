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
//! What one drain of the inbox asks of the frame loop.

use crate::setup::WindowBinding;

#[derive(Default)]
pub(in crate::runner) struct DrainResult {
    pub repaint: bool,
    /// The lit frame control changed and nothing else asked for a repaint:
    /// only the controls put out and lit are presented (hover_part.rs).
    pub hover: bool,
    pub close: bool,
    pub minimize: bool,
    pub maximize: bool,
    pub restore: bool,
    /// The desktop shell raised the window and the WM gave it the keyboard
    /// (control.rs): the raise is said then, never before the keys follow.
    pub raised: bool,
    pub move_to: Option<(u32, u32)>,
    /// A drag of the title bar of the maximized window left full screen there
    /// (drag/unmaximize.rs); the last of the drain, nearest the pointer.
    pub unmaximize: Option<super::super::drag::Grip>,
    pub resize_to: Option<(u32, u32)>,
    /// A drag of the left or top edge: origin and size together.
    pub place: Option<nonos_toolkit::decorations::Placed>,
    /// The desktop shell asked for the window at x, y, width, height
    /// (control_frame.rs OP_PLACE_SELF); the last asked holds.
    pub place_self: Option<(u32, u32, u32, u32)>,
    /// Super and an arrow, which the desktop shell passed on
    /// (control_frame.rs OP_SNAP_SELF); the last pressed holds.
    pub snap: Option<super::super::snap_rule::Side>,
    /// The WM said the window took (true) or lost (false) the keyboard.
    pub focused: Option<bool>,
}

/// The window size, place and state, as one drain sees it.
#[derive(Clone, Copy)]
pub(in crate::runner) struct Frame {
    pub width: u32,
    pub height: u32,
    pub win_x: u32,
    pub win_y: u32,
    pub maximized: bool,
}

impl Frame {
    /// The window `binding` shows, maximised or not.
    pub fn of(binding: &WindowBinding, maximized: bool) -> Self {
        let b = binding;
        Frame { width: b.width, height: b.height, win_x: b.x, win_y: b.y, maximized }
    }
}
