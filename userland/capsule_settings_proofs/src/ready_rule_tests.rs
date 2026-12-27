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

//! Settings painted, then ticked, on a model clock where every field read
//! of a slow policy store takes half a second (capsule_settings ipc
//! timeout.rs) and the reads stop at the first one unanswered: the first
//! frame never waits for them, and the values come in right after it.

use crate::ready_rule::hydrate_now;

/// What one field read waits for its answer (ipc/timeout.rs).
const FIELD_MS: u64 = 500;
/// The fields a pass reads (ipc/hydrate.rs).
const FIELDS: u64 = 26;

struct App {
    painted: bool,
    hydrated: bool,
    now: u64,
    first_frame_at: Option<u64>,
    reads: u32,
}

impl App {
    fn new() -> Self {
        App { painted: false, hydrated: false, now: 0, first_frame_at: None, reads: 0 }
    }
    /// A paint as app.rs does it: ready, then draw.
    fn paint(&mut self, store_answers: bool) {
        if hydrate_now(self.painted, true, self.hydrated, true) {
            self.reads += 1;
            self.now += if store_answers { FIELDS * FIELD_MS } else { FIELD_MS };
            self.hydrated = store_answers;
        }
        self.now += 1;
        self.first_frame_at.get_or_insert(self.now);
        self.painted = true;
    }
    /// A tick as app_tick.rs does it.
    fn tick(&mut self) -> bool {
        if hydrate_now(self.painted, true, self.hydrated, true) {
            self.reads += 1;
            self.hydrated = true;
            return true;
        }
        false
    }
}

#[test]
fn the_first_frame_never_waits_for_the_store() {
    for answers in [true, false] {
        let mut app = App::new();
        app.paint(answers);
        assert_eq!(app.reads, 0);
        assert!(app.first_frame_at.unwrap() <= 1_000, "{:?}", app.first_frame_at);
    }
}

#[test]
fn the_values_come_in_on_the_tick_after_the_first_frame_and_repaint() {
    let mut app = App::new();
    app.paint(true);
    assert!(app.tick(), "the tick repaints with the values");
    assert!(app.hydrated);
    assert!(!app.tick(), "read once");
}

#[test]
fn the_second_paint_reads_them_when_no_tick_came_first() {
    let mut app = App::new();
    app.paint(true);
    app.paint(true);
    assert_eq!(app.reads, 1);
    assert!(app.hydrated);
}

#[test]
fn nothing_is_read_before_the_store_is_found_or_before_a_rest_is_out() {
    assert!(!hydrate_now(true, false, false, true));
    assert!(!hydrate_now(true, true, false, false));
    assert!(!hydrate_now(true, true, true, true));
    assert!(hydrate_now(true, true, false, true));
    assert!(!hydrate_now(false, true, false, true));
}
