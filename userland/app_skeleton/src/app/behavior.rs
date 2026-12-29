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

use super::{AppManifest, EventOutcome};
use crate::input::InputEvent;
use crate::paint::PaintBuffer;
use nonos_toolkit::decorations::Rect;

pub trait App {
    fn manifest(&self) -> AppManifest;
    fn on_event(&mut self, event: InputEvent) -> EventOutcome;
    fn paint(&mut self, fb: &mut PaintBuffer);

    fn on_tick(&mut self) -> bool {
        false
    }

    fn tick_interval_ms(&self) -> i64 {
        1000
    }

    /// Work the first frame is not drawn with (a store read, a library
    /// scanned, a folder listed), done once it is shown, so a peer slow to
    /// answer never keeps the window blank (runner/boot_steps.rs). True when
    /// the window must be painted again with what came in.
    fn after_first_frame(&mut self) -> bool {
        false
    }

    /// Whether the app has pending asynchronous work (a request in flight, a
    /// load) and must keep ticking promptly: the runner then yields between
    /// frames instead of sleeping to the next vblank, so the work advances where
    /// the scheduler's wake is unreliable; under `run` each wait is capped at a
    /// millisecond. Defaults to idle.
    fn busy(&self) -> bool {
        false
    }

    /// The part of the content area that changed since the last paint, in
    /// content coordinates, or None when the whole window must be redrawn.
    /// Called right before `paint`; an app that returns a rect promises its
    /// next `paint` redraws every pixel inside it and touches nothing else,
    /// so the runner skips the frame and commits only that rect. The
    /// default keeps the whole-window repaint every app had before.
    fn take_damage(&mut self) -> Option<Rect> {
        None
    }

    /// The buffer the next `paint` lands on is out of date beyond the rect
    /// `take_damage` just gave (the other buffer took frames since this one
    /// was drawn), so the runner draws the whole window into it: the next
    /// `paint` draws every pixel, as after a `take_damage` of None. An app
    /// that paints only its damage forgets it here; the default has none.
    fn paint_whole_next(&mut self) {}

    /// The window gained (true) or lost the keyboard, by the WM's word: told
    /// once per change, before the repaint the change brings. An app with a
    /// field that holds a secret closes it here; the default does nothing.
    fn focus_changed(&mut self, _focused: bool) {}

    /// Whether the `paint` that just ran drew the damage rect alone, as
    /// `take_damage` promised, and no more of the content. The runner then
    /// finishes the frame's rounded corners inside the rect alone; the rest
    /// already holds them, and blending them again darkened them a frame at
    /// a time. False, the default, for a paint that drew the whole content
    /// area: the corners are finished over all of it.
    fn painted_damage_alone(&self) -> bool {
        false
    }

    /// Width of an app-owned widget right aligned in the titlebar; zero, the
    /// default, keeps the whole bar. A width moves the title clear of it, hands
    /// `paint_accessory` a sub-buffer over it, and sends pointer events inside
    /// it to `on_accessory_event` rather than a drag; keys still go through
    /// `on_event`, so an accessory that takes text tracks its own focus.
    fn titlebar_accessory_w(&self) -> u32 {
        0
    }

    /// The ground of the frame and its title bar; None, the default, is the
    /// window ground of the theme. An app whose body lets the desktop show
    /// through gives the same ground here, so the window is one sheet.
    fn frame_ground(&self) -> Option<u32> {
        None
    }

    fn paint_accessory(&mut self, _fb: &mut PaintBuffer) {}

    fn on_accessory_event(&mut self, _event: InputEvent) -> EventOutcome {
        EventOutcome::Idle
    }

    /// Whether the app wants its window full screen: the green button's
    /// full screen, the whole display below the menubar with the dock hidden.
    /// Asked every frame. True from the start opens the window full screen;
    /// turning true later (Video while it plays) takes it full screen, and
    /// turning false gives back the rect it had, unless the person chose full
    /// screen themselves with green. Defaults to never asking.
    fn wants_full_screen(&self) -> bool {
        false
    }

    /// A rect the window should stand at, in thousandths of the work area
    /// (runner/rect_ask.rs); None, the default, leaves the window alone.
    fn wants_rect(&self) -> Option<crate::runner::work_rect::WorkRect> {
        None
    }

    /// The least content size, in logical pixels, the app's layout holds
    /// at: the window is never made smaller, and opens on a half of the
    /// screen when a half is no smaller (runner/half_fit.rs). None, the
    /// default, keeps three quarters of the size it opens at
    /// (runner/min_size.rs).
    fn min_size(&self) -> Option<(u32, u32)> {
        None
    }

    /// Asked when the window's close button is pressed. An app holding work
    /// the user would lose returns false, says so in its own window, and the
    /// window stays open; pressing close again is the user's answer. Defaults
    /// to closing.
    fn close_requested(&mut self) -> bool {
        true
    }

    /// A frame from a process other than the input router: an answer the app
    /// asked a service for without waiting. True repaints. Defaults to
    /// dropping it unread, as every frame not from the router always was.
    fn peer_frame(&mut self, _sender: u32, _frame: &[u8]) -> bool {
        false
    }
}
