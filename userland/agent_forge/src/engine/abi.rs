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

//! What the forge asks of a model and what it gets back. A planner, coder,
//! tester or reviewer is a model name and a conversation; the engine answers
//! with the text and what it cost in tokens, which the limit counts of the task.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    System,
    User,
    Assistant,
}

impl Speaker {
    pub fn word(self) -> &'static str {
        match self {
            Speaker::System => "system",
            Speaker::User => "user",
            Speaker::Assistant => "assistant",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub speaker: Speaker,
    pub text: String,
}

impl Message {
    pub fn system(text: impl Into<String>) -> Message {
        Message { speaker: Speaker::System, text: text.into() }
    }

    pub fn user(text: impl Into<String>) -> Message {
        Message { speaker: Speaker::User, text: text.into() }
    }

    pub fn assistant(text: impl Into<String>) -> Message {
        Message { speaker: Speaker::Assistant, text: text.into() }
    }
}

#[derive(Clone, Debug)]
pub struct Ask<'a> {
    /// The model, as the graph `role` lines name it.
    pub model: &'a str,
    pub messages: &'a [Message],
    pub max_tokens: u32,
    /// Sampling temperature in thousandths; 0 is greedy.
    pub temperature_milli: u32,
    /// The same seed and conversation give the same answer.
    pub seed: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub text: String,
    pub tokens_in: u64,
    pub tokens_out: u64,
    /// The receipt of the engine for the answer, by its digest, where the engine
    /// gives one (Tide receipt_v1).
    pub receipt: Option<[u8; 32]>,
    /// The engine.tide session that made the answer, as its open_session
    /// numbered it (from 1): what its `engine_agent` records name. 0 when no
    /// engine.tide session made it: llama.cpp, a script, or Tide run in the
    /// the process of the forge, which writes no engine_agent records.
    pub session: u64,
}

#[derive(Debug)]
pub enum EngineError {
    /// No model of that name is installed.
    UnknownModel(String),
    /// The engine could not be reached or failed to answer.
    Failed(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::UnknownModel(m) => write!(f, "no model named {m} is installed"),
            EngineError::Failed(why) => write!(f, "the engine failed: {why}"),
        }
    }
}

pub trait Engine {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError>;
}
