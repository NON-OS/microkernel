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
//! The ink of the duration beside a command block.
extern crate alloc;
use crate::viewer::gallery::input::GalleryAction;
use crate::viewer::gallery::{input as gin, paint as gpaint};
use crate::viewer::keys::on_key;
use crate::viewer::manifest::manifest;
use crate::viewer::pointer::{on_button_up, on_pointer, on_wheel};
use crate::viewer::says::rescan_on_press;
use crate::viewer::state::{Mode, ViewerState};
use crate::viewer::target::{target_at, Target};
use crate::viewer::{load, render, tick};
use nonos_app_skeleton::input::{KEY_BACKSPACE, KEY_ESC};
use nonos_app_skeleton::{App, AppManifest, EventOutcome, InputEvent, InputKind, PaintBuffer};
use nonos_libc::{mk_getpid, mk_time_millis};

pub struct ViewerApp {
    st: ViewerState,
}

impl ViewerApp {
    pub fn new() -> Self {
        let mut st = ViewerState::new();
        // The store refuses a request whose claimed owner is not the process
        // sending it. A lookup of "app.image_viewer" names the base service, so
        // an on-demand instance (app.image_viewer.1, .2) claimed another pid,
        // and a lookup that missed claimed 0: every list and read came back
        // "access denied". The kernel's answer for this process is the one.
        st.owner_pid = mk_getpid();
        st.started_ms = mk_time_millis();
        ViewerApp { st }
    }

    /// What the event does to the view, hover and press aside.
    fn route(&mut self, event: InputEvent) -> EventOutcome {
        if self.st.mode == Mode::Gallery {
            // A store that could not be listed, or held no image, is asked
            // again on the next key or click, by the tick: never per pointer
            // move, never in a loop.
            let press = matches!(event.kind, InputKind::KeyDown | InputKind::ButtonDown);
            let g = &self.st.gallery;
            if press && rescan_on_press(g.scanned, g.scan_error, g.entries.len()) {
                self.st.gallery.scanned = false;
            }
            return gallery_event(&mut self.st, &event);
        }
        if event.kind == InputKind::KeyDown
            && (event.code == KEY_ESC || event.code == KEY_BACKSPACE)
        {
            self.st.mode = Mode::Gallery;
            // The slideshow belongs to the single view; it does not carry on
            // unseen behind the gallery.
            self.st.slideshow_on = false;
            return EventOutcome::Repaint;
        }
        match event.kind {
            InputKind::Wheel => on_wheel(&mut self.st, &event),
            InputKind::ButtonDown => {
                // Only where the buttons are drawn: the same test paints them.
                let nav = target_at(&self.st.shown(), event.x, event.y).and_then(Target::step);
                if let Some(d) = nav {
                    load::step(&mut self.st, d);
                    return EventOutcome::Repaint;
                }
                self.st.dragging = true;
                self.st.drag_x = event.x;
                self.st.drag_y = event.y;
                self.st.swipe_start_x = event.x;
                self.st.swipe_start_y = event.y;
                EventOutcome::Idle
            }
            InputKind::PointerAbs => on_pointer(&mut self.st, &event),
            InputKind::ButtonUp => on_button_up(&mut self.st, &event),
            InputKind::KeyDown => on_key(&mut self.st, event.code),
            _ => EventOutcome::Idle,
        }
    }
}

impl App for ViewerApp {
    fn manifest(&self) -> AppManifest {
        manifest()
    }

    /// The pointer is fed before the event acts and named again after, since
    /// a click or the wheel can change what lies under it. A change of hover
    /// or press repaints; anything else answers as the event does.
    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        let lit = self.st.hover.feed(&self.st.shown(), &event);
        let out = self.route(event);
        let moved = self.st.hover.rehover(&self.st.shown());
        if out == EventOutcome::Idle && (lit || moved) {
            return EventOutcome::Repaint;
        }
        out
    }

    fn paint(&mut self, fb: &mut PaintBuffer) {
        self.st.view_w = fb.width;
        self.st.view_h = fb.height;
        match self.st.mode {
            Mode::Gallery => {
                let lit = lit_tile(&self.st);
                gpaint::paint_gallery(&mut self.st.gallery, fb, lit)
            }
            Mode::Single => render::paint(&mut self.st, fb),
        }
    }

    fn on_tick(&mut self) -> bool {
        tick::tick(&mut self.st)
    }

    fn tick_interval_ms(&self) -> i64 {
        crate::viewer::arg_cadence::TICK_MS
    }
}

/// The gallery tile the pointer lights, if any.
fn lit_tile(st: &ViewerState) -> Option<usize> {
    match st.hover.over {
        Some(t @ Target::Tile(i)) if st.hover.look(&st.shown(), t).hovered => Some(i),
        _ => None,
    }
}

fn gallery_event(st: &mut ViewerState, event: &InputEvent) -> EventOutcome {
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
