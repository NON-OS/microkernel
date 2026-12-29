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

//! What a person watching the run sees, as it happens: who works, the
//! words of the model as they come, each file and diff, each test run with
//! what it printed, each retry with its reason. The capsule prints it in the
//! Terminal; the host tests keep it.

/// Who works at a moment of the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Planner,
    Coder,
    Tester,
    Reviewer,
    /// The run itself: the approval, a retry, the end.
    Run,
}

impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Role::Planner => "planner",
            Role::Coder => "coder",
            Role::Tester => "tester",
            Role::Reviewer => "reviewer",
            Role::Run => "run",
        }
    }
}

/// Where the run says what it does.
pub trait Show {
    /// One line from `who`.
    fn line(&mut self, who: Role, text: &str);
    /// A piece of the words of the model, as `who` is given them.
    fn words(&mut self, who: Role, piece: &str);
    /// A whole text under a title: a sealed test, a diff, a test output.
    fn block(&mut self, who: Role, title: &str, body: &str);
}

/// Nobody watching.
pub struct Unseen;

impl Show for Unseen {
    fn line(&mut self, _: Role, _: &str) {}
    fn words(&mut self, _: Role, _: &str) {}
    fn block(&mut self, _: Role, _: &str, _: &str) {}
}
