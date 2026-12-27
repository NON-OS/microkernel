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

//! Whose an event is while the lock screen covers: the power-off question
//! over the lock takes every key and press while it is up; otherwise the
//! Power key asks it, the other system keys act, a chord is dropped, a key
//! edits the field, or works the buttons that stand in for it while the
//! record cannot be read (unread.rs), and nothing else is anyone's.

/// An event as the lock sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// A key press: the Power key, another system key, held with a chord.
    Key { power: bool, system: bool, chord: bool },
    /// A button press or a touch.
    Press,
    /// Motion, a release, the wheel.
    Other,
}

/// Where the event goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locked {
    /// To the power-off question that is up over the lock.
    Prompt,
    /// Put the power-off question up.
    AskPowerOff,
    /// A system key other than Power: volume, brightness, lid.
    SystemKey,
    /// A key for the field.
    Field,
    /// A key or press for Try again and Power off, while the record cannot
    /// be read.
    Buttons,
    /// Nobody's.
    Drop,
}

pub fn route(seen: Seen, prompt_up: bool, buttons_up: bool) -> Locked {
    match seen {
        Seen::Key { .. } | Seen::Press if prompt_up => Locked::Prompt,
        Seen::Key { power: true, .. } => Locked::AskPowerOff,
        Seen::Key { system: true, .. } => Locked::SystemKey,
        Seen::Key { chord: true, .. } => Locked::Drop,
        Seen::Key { .. } | Seen::Press if buttons_up => Locked::Buttons,
        Seen::Key { .. } => Locked::Field,
        Seen::Press | Seen::Other => Locked::Drop,
    }
}
