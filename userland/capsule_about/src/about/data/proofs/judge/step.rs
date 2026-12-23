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

//! One line of the board, and all its detail page says.

use alloc::string::String;
use alloc::vec::Vec;

use super::state::State;

/// The lines of the board, in the order it draws them: the boot chain, then
/// what the kernel can settle about this machine now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Loader,
    Signature,
    Rollback,
    Proof,
    Kernel,
    Programs,
    Document,
    Route,
    Memory,
    Kept,
    Authority,
}

pub const CHAIN: [Item; 6] =
    [Item::Loader, Item::Signature, Item::Rollback, Item::Proof, Item::Kernel, Item::Programs];

const UNPROVEN: &str = "The answer comes from a kernel that is not proven on this boot.";

/// A value shown whole on the detail page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub label: &'static str,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub item: Item,
    pub state: State,
    /// The state in the words of this line, when they say more than its own.
    pub word: &'static str,
    /// The result in one short run: a hash cut short, a count, a name.
    pub result: String,
    /// Why the state is what it is, in a sentence.
    pub reason: String,
    pub values: Vec<Value>,
}

impl Step {
    pub fn new(item: Item, state: State, result: &str, reason: &str) -> Self {
        Step {
            item,
            state,
            word: state.word(),
            result: result.into(),
            reason: reason.into(),
            values: Vec::new(),
        }
    }

    pub fn worded(mut self, word: &'static str) -> Self {
        self.word = word;
        self
    }

    pub fn value(mut self, label: &'static str, text: String) -> Self {
        self.values.push(Value { label, text });
        self
    }

    pub fn proven(&self) -> bool {
        self.state == State::Proven
    }

    /// What a kernel answers counts as proven only from a kernel that is.
    pub fn backed(self, kernel_proven: bool) -> Self {
        if !self.proven() || kernel_proven {
            return self;
        }
        let state = State::NotCovered;
        Step { state, word: state.word(), reason: UNPROVEN.into(), ..self }
    }
}
