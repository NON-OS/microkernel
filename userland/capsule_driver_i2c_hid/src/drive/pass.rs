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

//! One pass of the serving loop, between two waits on its inbox: whatever
//! is due of looking for the pad, looking at its line and reading it.

use super::doorbell::{look, Look};
use super::rang::after_ring;
use super::reset::set_up_owed;
use crate::input::{key_tick, pad_tick, poll, screen_tick};
use crate::setup::{reprobe, reprobe_rest_ms};
use crate::state::{LastRead, State};

/// The most reports read after one ring beyond the first: an edge-triggered
/// line rings once for all a device has queued, so they are read on until
/// the device has none.
pub const DRAIN_MAX: u32 = 16;

pub fn pass(state: &mut State, now_ms: u64) {
    if state.done || !state.pace.due(now_ms) {
        return;
    }
    if !state.found() {
        reprobe(state);
        let rest = reprobe_rest_ms(now_ms.saturating_sub(state.probe_since_ms));
        state.pace.after(now_ms, if state.found() { 0 } else { rest });
        return;
    }
    // A set-up a reset is owed waits for the holdoff, not for a report.
    set_up_owed(state);
    // A finger whose lift was lost is let go, quiet line or not.
    screen_tick(state, now_ms);
    pad_tick(state, now_ms);
    key_tick(state, now_ms);
    let rang = match look(state, now_ms) {
        // A quiet line is trusted only once a read found nothing left.
        Look::Quiet if state.last_read != LastRead::Report => {
            state.pace.read(now_ms, false);
            return;
        }
        Look::Quiet => false,
        Look::Rang => true,
        Look::Timed => false,
    };
    let mut fresh = poll(state);
    if rang {
        after_ring(state);
        let mut more = 0;
        while state.last_read == LastRead::Report && more < DRAIN_MAX {
            fresh |= poll(state);
            more += 1;
        }
    }
    state.pace.read(now_ms, fresh);
}
