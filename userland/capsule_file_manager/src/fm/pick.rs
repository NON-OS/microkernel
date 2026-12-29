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

//! A program in front asks Files for one file (nonos_pick_wire): Files comes
//! up in Browse and its footer says which program asks, by the name the
//! kernel holds for it, and what for. Enter on a file picks it, or for a
//! save Ctrl+Enter saves into the folder shown; Esc says no. The buttons in
//! the footer do the same with the pointer. A save onto a file already
//! there asks first, and only Enter on that question writes over it.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::stat;
use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind, KEY_ENTER, KEY_ESC, MOD_CTRL};
use nonos_pick_wire::{says, Chose, Desk, Sender, Store, Want, P_OK};

use super::entries::Entry;
use super::human_size::human_size;
use super::pick_store::VfsStore;
use super::refresh::refresh;
use super::screen::Screen;
use super::state::{Mode, State};

pub const PICKED: &[u8] = b"the file goes to the program that asked";
pub const SAVING: &[u8] = b"saving the file here";
pub const SAID_NO: &[u8] = b"no file was given";
pub const KEPT: &[u8] = b"the file there is kept; pick another folder, or Esc says no";
pub const KEPT_ON_DISK: &[u8] = b"Kept: it will be here after power off";

/// The pick Files holds, and whether the person is asked about writing over
/// a file of the same name.
#[derive(Default)]
pub struct Pick {
    pub desk: Desk,
    pub asking: bool,
}

/// What the footer's two buttons do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Pick,
    SaveHere,
    WriteOver,
    Keep,
    KeepFile,
    SayNo,
}

/// The reply to a pick frame from `from`; when it opens a pick the window
/// shows a folder, ready for the person.
pub fn heard(
    state: &mut State,
    from: &Sender,
    frame: &[u8],
    now_ms: u64,
    store: &mut dyn Store,
) -> Vec<u8> {
    let was = state.pick.desk.showing().is_some();
    let reply = state.pick.desk.call(from, frame, now_ms, store);
    if !was && state.pick.desk.showing().is_some() {
        state.pick.asking = false;
        (state.mode, state.preview) = (Mode::Browse, None);
        if state.screen != Screen::Browse {
            state.screen = Screen::Browse;
            refresh(state);
        }
    }
    reply
}

/// The pick ends when its asker is gone or silent; true when it ended now.
pub fn tick(state: &mut State, now_ms: u64, alive: bool, store: &mut dyn Store) -> bool {
    let ended = state.pick.desk.tick(now_ms, alive, store);
    if ended {
        state.pick.asking = false;
    }
    ended
}

/// The footer's words while a pick waits, and its two buttons.
pub fn words(state: &State) -> Option<(String, [Act; 2])> {
    let s = state.pick.desk.showing()?;
    let who = if s.who.is_empty() { "a program" } else { s.who };
    Some(match (s.want, state.pick.asking) {
        (Want::Save { name, .. }, true) => (
            format!("{name} is already here: Enter writes over it, Esc keeps it"),
            [Act::WriteOver, Act::Keep],
        ),
        (Want::Save { total, name }, false) => (
            format!(
                "{who} saves {name} ({}): Ctrl+Enter saves here, Esc says no",
                human_size(*total)
            ),
            [Act::SaveHere, Act::SayNo],
        ),
        (Want::Keep { path }, _) => (
            format!("{who} asks to keep {path} after power off: Enter keeps it, Esc says no"),
            [Act::KeepFile, Act::SayNo],
        ),
        (Want::Open { max }, _) => (
            format!(
                "{who} asks for a file of up to {}: Enter picks it, Esc says no",
                human_size(*max)
            ),
            [Act::Pick, Act::SayNo],
        ),
    })
}

pub fn label(act: Act) -> &'static str {
    match act {
        Act::Pick => "Pick this file",
        Act::SaveHere => "Save here",
        Act::WriteOver => "Write over it",
        Act::Keep => "Keep it",
        Act::KeepFile => "Keep after power off",
        Act::SayNo => "Say no",
    }
}

/// Enter or a double click on `entry` while a pick waits: a file picked or
/// saved beside; None while no pick waits, or for a folder, which opens.
pub fn chose(state: &mut State, entry: &Entry) -> Option<EventOutcome> {
    let want = state.pick.desk.showing()?.want;
    let open = matches!(want, Want::Open { .. });
    if entry.is_dir || matches!(want, Want::Keep { .. }) {
        return None;
    }
    let what = if open { Act::Pick } else { Act::SaveHere };
    if !super::pick_foot::offers(state, what) {
        return Some(EventOutcome::Idle);
    }
    let mut store = VfsStore { owner_pid: state.owner_pid };
    Some(act(state, what, &mut store))
}

/// A key while a pick waits in Browse: Esc, Ctrl+Enter, and Enter on the
/// question; None for every other key, which does what it always does.
pub fn key(state: &State, event: &InputEvent) -> Option<Act> {
    let s = state.pick.desk.showing()?;
    if event.kind != InputKind::KeyDown || !matches!(state.mode, Mode::Browse) {
        return None;
    }
    let save = matches!(s.want, Want::Save { .. });
    let keep = matches!(s.want, Want::Keep { .. });
    let ctrl = event.flags & MOD_CTRL != 0;
    match (event.code, state.pick.asking) {
        (KEY_ESC, true) => Some(Act::Keep),
        (KEY_ESC, false) => Some(Act::SayNo),
        (KEY_ENTER, true) => Some(Act::WriteOver),
        (KEY_ENTER, false) if save && ctrl => Some(Act::SaveHere),
        (KEY_ENTER, false) if keep => Some(Act::KeepFile),
        _ => None,
    }
}

/// What a button, a key or a choice does.
pub fn act(state: &mut State, what: Act, store: &mut dyn Store) -> EventOutcome {
    let desk = &mut state.pick.desk;
    state.status = match what {
        Act::Pick => {
            let Some(e) = state.entries.get(state.cursor).filter(|e| !e.is_dir) else {
                state.status = b"move to a file first";
                return EventOutcome::Repaint;
            };
            let size =
                e.size.or_else(|| stat(state.owner_pid, e.full_path.as_bytes()).ok().map(|s| s.0));
            match desk.choose_open(&e.full_path, size.unwrap_or(0)) {
                Chose::Done => PICKED,
                Chose::AskFirst => SAID_NO,
                Chose::Not(st) => says(st).as_bytes(),
            }
        }
        Act::SaveHere | Act::WriteOver => {
            let over = what == Act::WriteOver;
            match desk.choose_save(&state.prefix, over, store) {
                Chose::Done => {
                    state.pick.asking = false;
                    SAVING
                }
                Chose::AskFirst => {
                    state.pick.asking = true;
                    state.status
                }
                Chose::Not(st) => says(st).as_bytes(),
            }
        }
        Act::Keep => {
            state.pick.asking = false;
            KEPT
        }
        Act::KeepFile => {
            let status = desk.choose_keep(store);
            refresh(state);
            match status {
                P_OK => KEPT_ON_DISK,
                st => says(st).as_bytes(),
            }
        }
        Act::SayNo => {
            desk.refuse();
            state.pick.asking = false;
            SAID_NO
        }
    };
    EventOutcome::Repaint
}
