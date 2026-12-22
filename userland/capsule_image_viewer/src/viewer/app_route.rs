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
//! The window's routes past its dispatch: the tile the pointer lights, what
//! an event on the gallery opens, and a press on the single view.

use crate::viewer::gallery::input::{self as gin, GalleryAction};
use crate::viewer::load;
use crate::viewer::state::{Mode, ViewerState};
use crate::viewer::target::{target_at, Target};
use nonos_app_skeleton::{EventOutcome, InputEvent};

/// The gallery tile the pointer lights, if any.
pub(super) fn lit_tile(st: &ViewerState) -> Option<usize> {
    match st.hover.over {
        Some(t @ Target::Tile(i)) if st.hover.look(&st.shown(), t).hovered => Some(i),
        _ => None,
    }
}

pub(super) fn gallery_event(st: &mut ViewerState, event: &InputEvent) -> EventOutcome {
    match gin::on_event(&mut st.gallery, event, st.view_w, st.view_h) {
        GalleryAction::Open(path) => {
            load::open_path(st, &path);
            st.dir = st.gallery.entries.iter().map(|e| e.path.clone()).collect();
            st.idx = st.gallery.sel;
            st.mode = Mode::Single;
            EventOutcome::Repaint
        }
        GalleryAction::Repaint => EventOutcome::Repaint,
        GalleryAction::None => EventOutcome::Idle,
    }
}

/// A press on the single view: prev or next where those buttons are drawn,
/// since the same test paints them, and the start of a drag anywhere else.
pub(super) fn single_press(st: &mut ViewerState, event: &InputEvent) -> EventOutcome {
    let nav = target_at(&st.shown(), event.x, event.y).and_then(Target::step);
    if let Some(d) = nav {
        load::step(st, d);
        return EventOutcome::Repaint;
    }
    st.dragging = true;
    (st.drag_x, st.drag_y) = (event.x, event.y);
    (st.swipe_start_x, st.swipe_start_y) = (event.x, event.y);
    EventOutcome::Idle
}
