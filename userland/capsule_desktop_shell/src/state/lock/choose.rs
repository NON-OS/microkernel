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

//! The prompt that chooses the passphrase (none set) or changes it (the
//! current one first). Enter moves on; the new one is typed twice and must
//! meet `nonos_lock::rules` before it is sent.

use nonos_lock::rules::Refusal;

use super::field::Field;
use super::keys::{edit, Edit};

mod step;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// None is set: the first one.
    First,
    /// Change the one set, which is asked for first.
    Change,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChooseStep {
    Current,
    New,
    Again,
    /// Sent to the keyring; its answer is awaited.
    Saving,
    /// The kept chats cannot be opened: the change goes on only if the
    /// person gives them up.
    GiveUp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChooseNote {
    #[default]
    None,
    Refused(Refusal),
    /// The current passphrase was wrong.
    Wrong,
    /// Too soon after wrong entries.
    Wait,
    /// The keyring did not take it.
    Failed,
    /// The kept chats cannot be opened under the current passphrase.
    Stuck,
}

/// What a key in the prompt asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chosen {
    Nothing,
    Redraw,
    Cancel,
    /// Send current and new to the keyring.
    Save,
    /// Send them again, giving up the kept chats that cannot be opened.
    GiveUp,
}

pub struct Choose {
    purpose: Purpose,
    step: ChooseStep,
    pub current: Field,
    pub new: Field,
    pub again: Field,
    note: ChooseNote,
}

impl Choose {
    pub fn new(purpose: Purpose) -> Choose {
        let step = match purpose {
            Purpose::First => ChooseStep::New,
            Purpose::Change => ChooseStep::Current,
        };
        Choose {
            purpose,
            step,
            current: Field::default(),
            new: Field::default(),
            again: Field::default(),
            note: ChooseNote::None,
        }
    }

    pub fn purpose(&self) -> Purpose {
        self.purpose
    }

    pub fn step(&self) -> ChooseStep {
        self.step
    }

    pub fn note(&self) -> ChooseNote {
        self.note
    }

    fn field(&mut self) -> Option<&mut Field> {
        match self.step {
            ChooseStep::Current => Some(&mut self.current),
            ChooseStep::New => Some(&mut self.new),
            ChooseStep::Again => Some(&mut self.again),
            ChooseStep::Saving | ChooseStep::GiveUp => None,
        }
    }

    pub fn key(&mut self, code: u32) -> Chosen {
        // The question whether to give the kept chats up: Enter gives them
        // up, Escape keeps them and closes the prompt.
        if self.step == ChooseStep::GiveUp {
            return match code {
                super::keys::KEY_ENTER => self.enter(),
                super::keys::KEY_ESC => Chosen::Cancel,
                _ => Chosen::Nothing,
            };
        }
        let Some(field) = self.field() else {
            return Chosen::Nothing;
        };
        match edit(field, code) {
            Edit::Typed => Chosen::Redraw,
            Edit::Ignored => Chosen::Nothing,
            Edit::Escape => Chosen::Cancel,
            Edit::Enter => self.enter(),
        }
    }
}
