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
//! The ways to play and the keys between them. Work: the agents at work, their code, tests and
//! review. Watch: the city as it happens. Command: the user at the town hall, halting or resuming an
//! agent. Spectate: the city of another person, read-only. Street: on foot among the agents, Tab to
//! the next one, H, Y and N as in Command once near. In every mode the time slider keys rewind, play
//! and fork, R lists the recordings, and Z stills the decoration. Where the
//! panels do not all fit, at a large text size, Page Down and Page Up turn
//! the pages they are laid on (hud/room.rs).

use nonos_app_skeleton::{
    KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_LEFT, KEY_PAGE_DOWN, KEY_PAGE_UP, KEY_RIGHT,
    KEY_TAB, KEY_UP,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Work,
    Watch,
    Command,
    Spectate,
    Street,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,
    Switch(Mode),
    Legend,
    Look,
    /// Step to the next art direction (nonos_toolkit design::city_theme).
    Theme,
    /// Bring the neon view one step closer (true) or farther.
    Zoom(bool),
    /// Move the pick: the recording while the list is open, else the agent.
    Pick(i32),
    /// Open or close the list of recordings, and open the one picked.
    Recordings,
    Open,
    /// Go and stand behind the next agent, in Street.
    NextAgent,
    /// Halt the picked agent, or set it back to its task if halted.
    Toggle,
    /// Approve (true) or refuse the next sealed suite awaiting the user.
    Approve(bool),
    /// The time slider: seek by this many ms, play or pause, a speed up or
    /// down, back to live, fork from the moment shown.
    Seek(i64),
    PlayPause,
    Speed(bool),
    Live,
    Fork,
    /// The Agora: open or close its panel; greet every peer, visit or
    /// message the picked one, paste the address of a peer, open or close this
    /// city to visitors.
    Agora,
    /// Open or close the receipt panel.
    Receipt,
    /// Open or close the proof panel.
    Proofs,
    Greet,
    Visit,
    Compose,
    Paste,
    Gate,
    Close,
    Still,
    /// Turn to the next page of panels (1) or the one before (-1).
    Page(i32),
}

/// Whether the hand of the user reaches the agents and the hall (Command, Street).
fn hands(mode: Mode) -> bool {
    matches!(mode, Mode::Command | Mode::Street)
}

/// How far a press of Left or Right moves the playhead.
pub const SEEK_MS: i64 = 10_000;

pub fn on_key(mode: Mode, code: u32) -> Action {
    let letter = char::from_u32(code).map(|c| c.to_ascii_lowercase());
    match (code, letter) {
        (KEY_ESC, _) => Action::Close,
        (_, Some('w')) => Action::Switch(Mode::Work),
        (_, Some('q')) => Action::Switch(Mode::Watch),
        (_, Some('c')) => Action::Switch(Mode::Command),
        (_, Some('s')) => Action::Switch(Mode::Spectate),
        (_, Some('e')) if mode == Mode::Street => Action::Switch(Mode::Watch),
        (_, Some('e')) => Action::Switch(Mode::Street),
        (KEY_TAB, _) if mode == Mode::Street => Action::NextAgent,
        (_, Some('l')) => Action::Legend,
        (_, Some('d')) => Action::Look,
        (_, Some('t')) => Action::Theme,
        (_, Some('+' | '=')) => Action::Zoom(true),
        (_, Some('-' | '_')) => Action::Zoom(false),
        (KEY_LEFT, _) => Action::Seek(-SEEK_MS),
        (KEY_RIGHT, _) => Action::Seek(SEEK_MS),
        (KEY_END, _) => Action::Live,
        (_, Some(' ')) => Action::PlayPause,
        (_, Some(']')) => Action::Speed(true),
        (_, Some('[')) => Action::Speed(false),
        (_, Some('f')) => Action::Fork,
        (_, Some('a')) => Action::Agora,
        (_, Some('k')) => Action::Receipt,
        (_, Some('i')) => Action::Proofs,
        (_, Some('g')) => Action::Greet,
        (_, Some('v')) => Action::Visit,
        (_, Some('m')) => Action::Compose,
        (_, Some('p')) => Action::Paste,
        (_, Some('o')) => Action::Gate,
        (KEY_UP, _) => Action::Pick(-1),
        (KEY_DOWN, _) => Action::Pick(1),
        (KEY_ENTER, _) => Action::Open,
        (KEY_PAGE_DOWN, _) => Action::Page(1),
        (KEY_PAGE_UP, _) => Action::Page(-1),
        (_, Some('r')) => Action::Recordings,
        (_, Some('z')) => Action::Still,
        (_, Some('h')) if hands(mode) => Action::Toggle,
        (_, Some('y')) if hands(mode) => Action::Approve(true),
        (_, Some('n')) if hands(mode) => Action::Approve(false),
        _ => Action::Nothing,
    }
}
