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
//! A press on the frame starts a resize on an edge or a move on the title
//! bar; the release commits the resize, once, so the surface is reallocated
//! a single time instead of on every step of the drag (which blinked).

use nonos_toolkit::decorations::{edges_at, hit_test_at, DecorationHit, Placed};

use super::state::{DragState, PointerAction};
use crate::input::InputEvent;

pub(in crate::runner) fn press(
    state: &mut DragState,
    (width, height): (u32, u32),
    (win_x, win_y): (u32, u32),
    maximized: bool,
    event: &InputEvent,
    quarters: u32,
) -> PointerAction {
    if event.x < 0 || event.y < 0 {
        return PointerAction::None;
    }
    let (x, y) = (event.x as u32, event.y as u32);
    (state.press_x, state.press_y) = (event.x, event.y);
    state.display = None;
    let edges = edges_at(width, height, maximized, x, y, quarters);
    if edges.any() {
        let base = Placed { x: win_x, y: win_y, w: width, h: height };
        state.resizing = Some((edges, base, base));
        state.active = false;
        state.title_press = None;
        return PointerAction::Held;
    } else if hit_test_at(width, height, maximized, x, y, quarters) == DecorationHit::Titlebar {
        if super::double::second_press(&mut state.title_press, state.clock_ms, (event.x, event.y)) {
            (state.active, state.resizing) = (false, None);
            return PointerAction::ToggleMaximize;
        }
        state.active = true;
        state.resizing = None;
        (state.base_x, state.base_y) = (win_x, win_y);
        state.origin = (win_x, win_y);
    } else {
        state.title_press = None;
    }
    PointerAction::None
}

/// The resize a drag ended on: held, and nothing applied, when it moved
/// nothing. A title bar that moved and is let go at an edge of the display
/// puts the window on that side.
pub(in crate::runner) fn release(state: &mut DragState, event: &InputEvent) -> PointerAction {
    let (moving, display) = (state.active, state.display);
    state.active = false;
    state.display = None;
    if let (true, Some(display)) = (moving, display) {
        let travel = (event.x as i64 - state.press_x as i64, event.y as i64 - state.press_y as i64);
        let (ox, oy) = state.origin;
        let pointer = (i64::from(ox) + event.x as i64, i64::from(oy) + event.y as i64);
        let top = super::super::chrome::menubar_h();
        let side = super::super::snap_rule::edge(pointer, display, top);
        if let (true, Some(side)) = (super::double::moved_off(travel), side) {
            return PointerAction::Snap(side);
        }
    }
    let Some((edges, base, now)) = state.resizing.take() else {
        return PointerAction::None;
    };
    if now == base {
        PointerAction::Held
    } else if edges.left || edges.top {
        PointerAction::Place(now)
    } else {
        PointerAction::ResizeTo(now.w, now.h)
    }
}
