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

//! The arrows, the page keys and the wheel. On a Proofs list the arrows move
//! the choice; everywhere else they scroll.

use nonos_app_skeleton::EventOutcome;

use crate::about::scroll_wheel::wheel_to;
use crate::about::section::Section;
use crate::about::state::State;
use crate::about::ui::metrics::scroll_step;

/// Lines a page key moves the choice by.
const PAGE_LINES: i32 = 8;

fn done(moved: bool) -> EventOutcome {
    match moved {
        true => EventOutcome::Repaint,
        false => EventOutcome::Idle,
    }
}

fn offset(state: &State) -> (u32, u32) {
    match state.section {
        Section::Proofs => (state.proofs.scroll, state.proofs_max_scroll()),
        _ => (state.scroll, state.max_scroll()),
    }
}

fn scroll_to(state: &mut State, to: u32) -> EventOutcome {
    let (now, max) = offset(state);
    let to = to.min(max);
    match state.section {
        Section::Proofs => state.proofs.scroll = to,
        _ => state.scroll = to,
    }
    done(to != now)
}

fn on_list(state: &State) -> bool {
    state.section == Section::Proofs && state.proofs.list().is_some()
}

fn moved(state: &mut State, moved: bool) -> EventOutcome {
    if moved {
        state.reveal_line();
    }
    done(moved)
}

pub fn line(state: &mut State, by: i32) -> EventOutcome {
    if on_list(state) {
        let went = state.proofs.step(by);
        return moved(state, went);
    }
    let step = scroll_step() as i32 * by;
    scroll_to(state, offset(state).0.saturating_add_signed(step))
}

pub fn page(state: &mut State, by: i32) -> EventOutcome {
    if on_list(state) {
        let went = state.proofs.step(by * PAGE_LINES);
        return moved(state, went);
    }
    let step = state.view_h.max(scroll_step()) as i32 * by;
    scroll_to(state, offset(state).0.saturating_add_signed(step))
}

pub fn jump(state: &mut State, end: bool) -> EventOutcome {
    if on_list(state) {
        let went = state.proofs.choose(if end { usize::MAX } else { 0 });
        return moved(state, went);
    }
    scroll_to(state, if end { u32::MAX } else { 0 })
}

pub fn wheel(state: &mut State, delta_y: i32) -> EventOutcome {
    let (now, max) = offset(state);
    scroll_to(state, wheel_to(now, max, delta_y))
}
