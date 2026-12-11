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

//! A task states and the moves section 4 of the ABI allows between them.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Pending,
    Ready,
    Building,
    Testing,
    Reviewing,
    Rewound,
    Merged,
    Exhausted,
    Blocked,
}

impl State {
    pub const ALL: [State; 9] = [
        State::Pending,
        State::Ready,
        State::Building,
        State::Testing,
        State::Reviewing,
        State::Rewound,
        State::Merged,
        State::Exhausted,
        State::Blocked,
    ];

    /// Whether the task may go from `self` to `to`. Nothing else ever moves it.
    pub fn may_move(self, to: State) -> bool {
        use State::*;
        matches!(
            (self, to),
            (Pending, Ready | Blocked)
                | (Ready, Building)
                | (Building, Testing | Rewound | Exhausted)
                | (Testing, Reviewing | Rewound | Exhausted)
                | (Reviewing, Merged | Rewound | Exhausted)
                | (Rewound, Ready | Exhausted)
        )
    }

    /// A state no move leaves.
    pub fn is_final(self) -> bool {
        matches!(self, State::Merged | State::Exhausted | State::Blocked)
    }

    /// An attempt is under way: its worktree is being written or judged.
    pub fn is_running(self) -> bool {
        matches!(self, State::Building | State::Testing | State::Reviewing)
    }

    pub fn word(self) -> &'static str {
        match self {
            State::Pending => "pending",
            State::Ready => "ready",
            State::Building => "building",
            State::Testing => "testing",
            State::Reviewing => "reviewing",
            State::Rewound => "rewound",
            State::Merged => "merged",
            State::Exhausted => "exhausted",
            State::Blocked => "blocked",
        }
    }
}
