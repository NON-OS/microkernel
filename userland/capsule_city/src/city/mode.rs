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
//! The three ways to play and the keys that move between them. Watch: one
//! prompt, hands off, the city as it happens. Command: the owner at the
//! town hall, choosing an agent and halting or resuming it. Spectate:
//! walking the city of another person, read-only.

use nonos_app_skeleton::{KEY_DOWN, KEY_ESC, KEY_UP};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Watch,
    Command,
    Spectate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,
    Switch(Mode),
    Legend,
    /// Move the agent picked in Command by this many places.
    Pick(i32),
    /// Halt the picked agent, or set it back to its task if halted.
    Toggle,
    Close,
}

pub fn on_key(mode: Mode, code: u32) -> Action {
    let letter = char::from_u32(code).map(|c| c.to_ascii_lowercase());
    match (code, letter) {
        (KEY_ESC, _) => Action::Close,
        (_, Some('w')) => Action::Switch(Mode::Watch),
        (_, Some('c')) => Action::Switch(Mode::Command),
        (_, Some('s')) => Action::Switch(Mode::Spectate),
        (_, Some('l')) => Action::Legend,
        (KEY_UP, _) if mode == Mode::Command => Action::Pick(-1),
        (KEY_DOWN, _) if mode == Mode::Command => Action::Pick(1),
        (_, Some('h')) if mode == Mode::Command => Action::Toggle,
        _ => Action::Nothing,
    }
}
