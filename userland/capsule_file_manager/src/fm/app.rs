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

use nonos_app_skeleton::{
    App, AppManifest, EventOutcome, InputEvent, InputKind, PaintBuffer, KEY_ESC,
};

use nonos_libc::{ipc_reply, mk_pid_alive, mk_uptime_ms};
use nonos_pick_wire::{is_pick, Sender, ASK_OPEN, ASK_SAVE};

use super::clipboard_paste::{cancel_copy, tick_copy};
use super::copy_job::PER_TICK;
use super::pick_store::VfsStore;

use super::event::on_event;
use super::manifest::manifest;
use super::paint::paint;
use super::persist_meta::persist_meta;
use super::refresh::refresh;
use super::state::State;
use super::target_at::rehover;

/// Milliseconds between the ticks of a copy running, and how many of them
/// make the second the polls keep to.
const COPY_TICK_MS: i64 = 16;
const POLL_EVERY: u32 = 60;

fn now_ms() -> u64 {
    u64::try_from(mk_uptime_ms()).unwrap_or(0)
}

pub struct FileManager {
    state: State,
    ticks: u32,
}

impl FileManager {
    pub fn new() -> Self {
        // Nothing is read before the first frame (after_first_frame).
        FileManager { state: State::new(), ticks: 0 }
    }
}

impl App for FileManager {
    fn manifest(&self) -> AppManifest {
        manifest()
    }

    fn min_size(&self) -> Option<(u32, u32)> {
        Some(super::manifest::LEAST)
    }

    /// The pointer is fed before the event acts and named again after, since a
    /// click or the wheel can change what lies under it. A change of hover or
    /// press repaints an event that would otherwise not.
    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        let pressed = match event.kind {
            InputKind::ButtonDown => super::pick_foot::button_at(&self.state, event.x, event.y),
            _ => super::pick::key(&self.state, &event),
        };
        if let Some(act) = pressed.filter(|a| super::pick_foot::offers(&self.state, *a)) {
            let mut store = VfsStore { owner_pid: self.state.owner_pid };
            return super::pick::act(&mut self.state, act, &mut store);
        }
        let (x, y) = (event.x, event.y);
        if event.kind == InputKind::ButtonDown && super::pick_foot::covers(&self.state, x, y) {
            return EventOutcome::Idle;
        }
        // Esc stops a copy running, and closing the window does too: neither
        // leaves the part made.
        if self.state.copy.is_some() && event.is_key_down() && event.code == KEY_ESC {
            cancel_copy(&mut self.state.copy, &mut self.state.status);
            refresh(&mut self.state);
            return EventOutcome::Repaint;
        }
        let lit = self.state.hover.feed(&event);
        let lit = rehover(&mut self.state) || lit;
        // A listing that failed is tried again on the user's next key or click,
        // one call per press: never from paint, and never once per pointer move,
        // since a store that has stopped answering costs a reply timeout a try.
        let press = matches!(event.kind, InputKind::KeyDown | InputKind::ButtonDown);
        if self.state.owner_pid == 0 || (press && self.state.load_error.is_some()) {
            refresh(&mut self.state);
        }
        let outcome = on_event(&mut self.state, event);
        let moved = rehover(&mut self.state);
        if outcome == EventOutcome::Close {
            cancel_copy(&mut self.state.copy, &mut self.state.status);
            persist_meta(&self.state);
        }
        if outcome == EventOutcome::Idle && (lit || moved) {
            return EventOutcome::Repaint;
        }
        outcome
    }

    fn paint(&mut self, fb: &mut PaintBuffer) {
        self.state.win_w = fb.width;
        self.state.win_h = fb.height;
        super::layout_measure::measure(&mut self.state, fb.height);
        // The store is asked only once the folder has been read, after the
        // first frame: a first paint draws the window as it is.
        if self.state.owner_pid != 0 {
            super::info_cache::sync_info(&mut self.state);
            super::home_count::sync_places(&mut self.state);
        }
        paint(&self.state, fb);
    }

    /// refresh reads the tags, favourites and preferences first, and stops at
    /// the first call the store does not answer.
    fn after_first_frame(&mut self) -> bool {
        refresh(&mut self.state);
        true
    }

    /// A copy running moves a slice each tick, at a frame's pace; the polls
    /// still run once a second, as they do with no copy.
    fn on_tick(&mut self) -> bool {
        let s = &mut self.state;
        let owner = s.pick.desk.owner();
        let mut store = VfsStore { owner_pid: s.owner_pid };
        let ended =
            owner.is_some_and(|g| super::pick::tick(s, now_ms(), mk_pid_alive(g), &mut store));
        let searching = super::screen_search::tick_search(s);
        let copying = tick_copy(&mut s.copy, PER_TICK, &mut s.status, &mut s.undo);
        if copying && s.copy.is_none() {
            refresh(s);
        }
        self.ticks = self.ticks.wrapping_add(1);
        if copying && s.copy.is_some() && !self.ticks.is_multiple_of(POLL_EVERY) {
            return true;
        }
        let opened = super::open_arg::poll_open_arg(s);
        super::stick_poll::poll_stick(s) || opened || copying || searching || ended
    }

    /// A pick frame from a program (nonos_pick_wire), answered to that pid
    /// alone; every other frame is dropped unread, as it always was.
    fn peer_frame(&mut self, sender: u32, frame: &[u8]) -> bool {
        if !is_pick(frame) {
            return false;
        }
        let asking = matches!(frame.get(4), Some(&ASK_OPEN | &ASK_SAVE));
        let facts = super::pick_sender::facts(sender, asking);
        let from = Sender { group: facts.group, in_front: facts.in_front, name: &facts.name };
        let mut store = VfsStore { owner_pid: self.state.owner_pid };
        let reply = super::pick::heard(&mut self.state, &from, frame, now_ms(), &mut store);
        if !reply.is_empty() {
            let _ = ipc_reply(sender, &reply);
        }
        true
    }

    fn tick_interval_ms(&self) -> i64 {
        if self.state.copy.is_some() || self.state.search.is_some() {
            COPY_TICK_MS
        } else {
            1000
        }
    }

    fn busy(&self) -> bool {
        self.state.copy.is_some() || self.state.search.is_some()
    }
}
