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

//! What every step of a run shares, and the two steps every role takes:
//! asking its model, and counting what that cost against the limit of the task.

use std::path::PathBuf;
use std::time::Instant;

use agent_graph::event::{Event, Spent};
use agent_graph::{Graph, Role, Unit};

use super::config::Config;
use super::error::ForgeError;
use super::heat::heat;
use super::recorder::Recorder;
use super::talk::keep;
use crate::engine::{Ask, Engine, Message};
use crate::purse::Keyring;
use crate::tree::Tree;

pub struct Work<'g, 'e, E: Engine> {
    pub graph: &'g Graph,
    pub rec: Recorder<'g>,
    pub engine: &'e mut E,
    pub cfg: &'e Config,
    pub dir: PathBuf,
    pub prompt: String,
    /// Each sealed test path and text, in the seal order of the graph.
    pub sealed: Vec<(String, String)>,
    pub green: Tree,
    /// Which sealed tests pass on the green tree.
    pub passing: Vec<bool>,
    /// The number of the next exchange kept in `talk/`.
    pub talks: u32,
    /// The keyring every payment an agent asks for is put to.
    pub keyring: &'e mut dyn Keyring,
    /// The agent of each task, as the keyring knows it.
    pub agents: Vec<[u8; 32]>,
}

/// How a step left the attempt.
pub enum Step<T> {
    Go(T),
    /// The task ran out of something and has ended `exhausted`.
    Ended,
}

impl<E: Engine> Work<'_, '_, E> {
    /// Asks `role` model on behalf of task `i` attempt `n`, and records
    /// what it cost. An engine that fails is an answer of nothing.
    pub fn ask(
        &mut self,
        i: u16,
        n: u16,
        role: Role,
        messages: &[Message],
    ) -> Result<Step<String>, ForgeError> {
        let since = Instant::now();
        let ask = Ask {
            model: &self.cfg.models[role as usize],
            messages,
            max_tokens: self.cfg.answer_tokens[role as usize],
            temperature_milli: heat(n, self.rec.project().runs[usize::from(i)].repeats),
            seed: self.cfg.seed + u64::from(n),
        };
        let (text, tokens, receipt) = match self.engine.ask(&ask) {
            Ok(a) => (a.text, a.tokens_in + a.tokens_out, a.receipt),
            Err(e) => (format!("(the engine failed: {e})"), 0, None),
        };
        let who = format!(
            "{}-{}-{n}",
            String::from_utf8_lossy(role.word()),
            String::from_utf8_lossy(&self.graph.tasks[usize::from(i)].id)
        );
        self.talks = keep(&self.dir, self.talks, &who, messages, &text, receipt)?;
        self.spent(i, n, tokens, since)?;
        Ok(match self.over(i)? {
            true => Step::Ended,
            false => Step::Go(text),
        })
    }

    /// Records tokens and the wall time since `since` against task `i`.
    pub fn spent(&mut self, i: u16, n: u16, tokens: u64, since: Instant) -> Result<(), ForgeError> {
        let wall_ms = since.elapsed().as_millis() as u64;
        self.rec.emit(i, n, Event::Used { tokens, wall_ms })
    }

    /// Ends task `i` if it has gone past a limit; says whether it did.
    pub fn over(&mut self, i: u16) -> Result<bool, ForgeError> {
        let run = &self.rec.project().runs[usize::from(i)];
        let limit = self.graph.tasks[usize::from(i)].limit;
        let past = |u: Unit| match u {
            Unit::Wall => run.used.get(u) > limit.get(u) * 1000,
            _ => run.used.get(u) > limit.get(u),
        };
        let attempt = run.attempt;
        match [Unit::Tokens, Unit::Wall].into_iter().find(|u| past(*u)) {
            Some(u) => {
                self.rec.emit(i, attempt, Event::Exhausted { spent: Spent::Unit(u) })?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// The text of the sealed tests task `i` proves.
    pub fn proves(&self, i: u16) -> Vec<(String, String)> {
        self.graph.tasks[usize::from(i)]
            .proves
            .iter()
            .map(|s| self.sealed[usize::from(*s)].clone())
            .collect()
    }
}
