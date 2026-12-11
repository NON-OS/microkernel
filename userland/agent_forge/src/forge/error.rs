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

use std::fmt;
use std::io;

use agent_graph::replay::Refusal;

use crate::engine::EngineError;

#[derive(Debug)]
pub enum ForgeError {
    Io(io::Error),
    /// The forge offered an event its own replay refused: a fault in the
    /// forge, never in the work of a model, so the run stops at once.
    Refused(Refusal),
    Engine(EngineError),
    /// The planner gave no graph the reader would take.
    Plan(String),
    /// An interrupted run that cannot be taken up again, and why.
    Resume(String),
    /// The keyring signed no receipt for the shipped run, and why.
    Receipt(String),
}

impl fmt::Display for ForgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ForgeError::Io(e) => write!(f, "{e}"),
            ForgeError::Refused(r) => write!(f, "the replay refused record {}: {}", r.seq, r.why),
            ForgeError::Engine(e) => write!(f, "{e}"),
            ForgeError::Plan(why) => write!(f, "no plan: {why}"),
            ForgeError::Receipt(why) => write!(f, "no signed receipt: {why}"),
            ForgeError::Resume(why) => write!(f, "the run cannot be resumed: {why}"),
        }
    }
}

impl From<io::Error> for ForgeError {
    fn from(e: io::Error) -> ForgeError {
        ForgeError::Io(e)
    }
}

impl From<EngineError> for ForgeError {
    fn from(e: EngineError) -> ForgeError {
        ForgeError::Engine(e)
    }
}
