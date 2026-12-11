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

//! An engine that answers from a script: the answers of each model in order, the
//! last one repeated once the list runs out. It keeps every conversation it
//! was asked, so a proof can read what each role was shown.

use std::collections::BTreeMap;

use agent_forge::engine::{Answer, Ask, Engine, EngineError, Message};

/// Tokens each answer is said to cost.
pub const COST: u64 = 100;

#[derive(Default)]
pub struct Script {
    answers: BTreeMap<String, Vec<String>>,
    pub asked: Vec<(String, Vec<Message>)>,
    /// How warm each question was asked, by model, in order.
    pub warmth: Vec<(String, u32)>,
}

impl Script {
    /// Adds an answer for `model`, after any it already has.
    pub fn answer(mut self, model: &str, text: &str) -> Script {
        self.answers.entry(model.into()).or_default().push(text.into());
        self
    }

    /// Every conversation `model` was asked, as one text each.
    pub fn shown(&self, model: &str) -> Vec<String> {
        self.asked
            .iter()
            .filter(|(m, _)| m == model)
            .map(|(_, ms)| ms.iter().map(|m| m.text.as_str()).collect::<Vec<_>>().join("\n"))
            .collect()
    }
}

impl Engine for Script {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        let n = self.asked.iter().filter(|(m, _)| m == ask.model).count();
        self.asked.push((ask.model.into(), ask.messages.to_vec()));
        self.warmth.push((ask.model.into(), ask.temperature_milli));
        let list =
            self.answers.get(ask.model).ok_or(EngineError::UnknownModel(ask.model.into()))?;
        let text = list.get(n).or(list.last()).cloned().unwrap_or_default();
        Ok(Answer { text, tokens_in: COST / 2, tokens_out: COST / 2, receipt: None, session: 0 })
    }
}
