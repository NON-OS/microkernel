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

//! File > Save and Keep: the document is saved where it is, then Files is
//! asked to keep it after power off. The person says yes or no in Files;
//! the Editor holds no right to keep a file and asks for nothing more.

use alloc::vec::Vec;

use nonos_pick_wire::{ask_keep_body, pick_frame, ASK_KEEP, P_OK, STATE};

use super::ctrl_save::write_to;
use super::keep_ask::{asked, heard, ALREADY, ASKED, LONG_PATH, NO_NAME, POLL_MS, SHUT};
use super::keep_call::call;
use super::menubar::keeps;
use super::state::State;

/// Save `state` where it is and ask Files to keep it.
pub(super) fn save_keep(state: &mut State, now_ms: u64) {
    if !keeps() {
        state.status = SHUT;
        return;
    }
    if state.path_len == 0 {
        state.status = NO_NAME;
        return;
    }
    if state.keep_wait.is_some() {
        state.status = ALREADY;
        return;
    }
    let path = state.path[..state.path_len].to_vec();
    if write_to(state, &path) {
        ask_keep(state, &path, now_ms, &mut call);
    }
}

/// Files, called with one frame: the real one, or a test's.
pub type Files<'a> = dyn FnMut(&[u8]) -> Option<super::keep_ask::Answer> + 'a;

/// Ask Files to keep the file just saved at `path`.
pub fn ask_keep(state: &mut State, path: &[u8], now_ms: u64, files: &mut Files) {
    let body: Option<Vec<u8>> = core::str::from_utf8(path).ok().and_then(ask_keep_body);
    let Some(frame) = body.and_then(|b| pick_frame(ASK_KEEP, P_OK, &b)) else {
        state.status = LONG_PATH;
        return;
    };
    match asked(files(&frame)) {
        Ok(pid) => {
            state.keep_wait = Some((pid, now_ms));
            state.status = ASKED;
        }
        Err(words) => state.status = words,
    }
}

/// Ask Files, every POLL_MS, whether the person answered; true when the
/// answer came and the status says it.
pub fn keep_tick(state: &mut State, now_ms: u64, files: &mut Files) -> bool {
    let Some((pid, polled)) = state.keep_wait else { return false };
    if now_ms.saturating_sub(polled) < POLL_MS {
        return false;
    }
    state.keep_wait = Some((pid, now_ms));
    let frame = pick_frame(STATE, P_OK, &[]).unwrap_or_default();
    let Some(words) = heard(files(&frame), pid) else { return false };
    state.keep_wait = None;
    state.status = words;
    true
}

/// keep_tick over Files itself.
pub(super) fn keep_tick_now(state: &mut State, now_ms: u64) -> bool {
    keep_tick(state, now_ms, &mut call)
}
