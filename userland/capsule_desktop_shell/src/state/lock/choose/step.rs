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

//! The steps of the choose prompt (choose.rs): Enter on the current one
//! moves to the new one; the new one must meet `nonos_lock::rules`; typed
//! again it must match, or both are wiped and asked for again; and a
//! refusal of the keyring wipes every field and starts over.

use nonos_lock::rules::{acceptable, chosen};

use super::{Choose, ChooseNote, ChooseStep, Chosen, Purpose};

impl Choose {
    /// The Save button: Enter on the step that is up.
    pub fn enter(&mut self) -> Chosen {
        match self.step {
            ChooseStep::Current if self.current.is_empty() => Chosen::Nothing,
            ChooseStep::Current => {
                self.step = ChooseStep::New;
                self.note = ChooseNote::None;
                Chosen::Redraw
            }
            ChooseStep::New => {
                match acceptable(self.new.bytes()) {
                    Ok(()) => {
                        self.step = ChooseStep::Again;
                        self.note = ChooseNote::None;
                    }
                    Err(r) => self.note = ChooseNote::Refused(r),
                }
                Chosen::Redraw
            }
            ChooseStep::Again => match chosen(self.new.bytes(), self.again.bytes()) {
                Ok(()) => {
                    self.step = ChooseStep::Saving;
                    self.note = ChooseNote::None;
                    Chosen::Save
                }
                Err(r) => {
                    self.new.clear();
                    self.again.clear();
                    self.step = ChooseStep::New;
                    self.note = ChooseNote::Refused(r);
                    Chosen::Redraw
                }
            },
            ChooseStep::GiveUp => {
                self.step = ChooseStep::Saving;
                Chosen::GiveUp
            }
            ChooseStep::Saving => Chosen::Nothing,
        }
    }

    /// The keyring kept the change back because the kept chats cannot be
    /// opened: the person is asked whether to give them up. What they typed
    /// stays for that one answer; Cancel wipes it.
    pub fn stuck(&mut self) {
        self.note = ChooseNote::Stuck;
        self.step = ChooseStep::GiveUp;
    }

    /// The keyring did not take it: the current one was wrong (or too soon
    /// after wrong ones), or it failed. Every field is wiped and the prompt
    /// starts again from its first step.
    pub fn refused(&mut self, note: ChooseNote) {
        self.current.clear();
        self.new.clear();
        self.again.clear();
        self.note = note;
        self.step = match self.purpose {
            Purpose::Change => ChooseStep::Current,
            Purpose::First => ChooseStep::New,
        };
    }
}
