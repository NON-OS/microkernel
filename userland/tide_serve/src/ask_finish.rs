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
//! The second half of a chat request: once the waves have run it to its
//! end, its inference record is kept, its session closed and its tokens
//! turned back to text.

use crate::ask::{Model, Pending};
use crate::chat::{split_reasoning, Reply};
use tide_abi::EndState;

impl Model<'_> {
    /// The answer of a request the waves have finished in `state`.
    pub fn finish(&mut self, mut p: Pending, state: EndState) -> Result<Reply, String> {
        let record = self.record(&p);
        let closed = self.engine.close_session(p.session).map_err(|n| format!("close: errno {n}"));
        let record = record?;
        closed?;
        if state == EndState::Memory {
            return Err("the engine had no room in memory for the answer".into());
        }
        if state == EndState::Stop {
            p.tokens.pop();
        }
        let completion_tokens = p.tokens.len() + (state == EndState::Stop) as usize;
        let mut text = String::from_utf8_lossy(&self.tokenizer.decode(&p.tokens)).into_owned();
        let cut = p.stop_texts.iter().filter_map(|s| text.find(s.as_str())).min();
        if let Some(at) = cut {
            text.truncate(at);
        }
        let finish = if state == EndState::Stop || cut.is_some() { "stop" } else { "length" };
        let (text, reasoning) = split_reasoning(&text);
        Ok(Reply {
            text,
            reasoning,
            prompt_tokens: p.prompt_tokens,
            completion_tokens,
            finish,
            record,
        })
    }

    /// The inference record of the request written to the records directory as
    /// `<digest>.bin`; its digest in hex, or None when none is kept.
    fn record(&self, p: &Pending) -> Result<Option<String>, String> {
        let Some(dir) = &self.records else { return Ok(None) };
        let (head, context, output) =
            self.engine.record(p.request).map_err(|n| format!("record: errno {n}"))?;
        let digest: String = head.digest().iter().map(|b| format!("{b:02x}")).collect();
        let bytes = tide_bench::records::encode(&head, &context, &output)?;
        let path = dir.join(format!("{digest}.bin"));
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Some(digest))
    }
}
