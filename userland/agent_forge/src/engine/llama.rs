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

//! The engine ABI over the server of llama.cpp: one model loaded at a time, on
//! the loopback, with no network beyond it. Asking for another model stops
//! the server and starts it on the file of that model.

use std::path::PathBuf;
use std::process::Child;
use std::time::Duration;

use serde_json::{json, Value};

use super::abi::{Answer, Ask, Engine, EngineError};
use super::http::request;

/// An installed model: the name the graph uses and its GGUF file.
#[derive(Clone, Debug)]
pub struct ModelFile {
    pub name: String,
    pub path: PathBuf,
    /// A LoRA adapter laid over the model, as the GGUF of llama.cpp.
    pub lora: Option<PathBuf>,
}

pub struct Llama {
    pub server: PathBuf,
    pub models: Vec<ModelFile>,
    pub port: u16,
    pub threads: u32,
    pub context: u32,
    /// The server process, and the model it has loaded.
    pub(super) running: Option<(String, Child)>,
}

/// The end-of-turn marks of the chat formats the installed models use: a
/// model whose template the server misreads would otherwise write on past
/// its answer, inventing the next turns.
const STOPS: [&str; 4] = ["<|im_end|>", "<|EOT|>", "<|endoftext|>", "<｜end▁of▁sentence｜>"];

const ANSWER: Duration = Duration::from_secs(1800);

impl Llama {
    pub fn new(
        server: PathBuf,
        models: Vec<ModelFile>,
        port: u16,
        threads: u32,
        context: u32,
    ) -> Llama {
        Llama { server, models, port, threads, context, running: None }
    }
}

impl Drop for Llama {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Engine for Llama {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        // A server that failed to load is started once more before the
        // question is given up on: a load can lose to a busy disk.
        if self.serve(ask.model).is_err() {
            self.serve(ask.model)?;
        }
        let messages: Vec<Value> = ask
            .messages
            .iter()
            .map(|m| json!({"role": m.speaker.word(), "content": m.text}))
            .collect();
        let body = json!({
            "messages": messages,
            "max_tokens": ask.max_tokens,
            "temperature": f64::from(ask.temperature_milli) / 1000.0,
            "seed": ask.seed,
            "cache_prompt": false,
            "stop": STOPS,
        });
        let (status, reply) =
            request(self.port, "POST", "/v1/chat/completions", body.to_string().as_bytes(), ANSWER)
                .map_err(EngineError::Failed)?;
        let v: Value =
            serde_json::from_slice(&reply).map_err(|e| EngineError::Failed(e.to_string()))?;
        if status != 200 {
            return Err(EngineError::Failed(format!("status {status}: {v}")));
        }
        let text = v["choices"][0]["message"]["content"]
            .as_str()
            .ok_or(EngineError::Failed("no content".into()))?;
        // The token budget of a task is held to these counts: an answer without
        // them would cost nothing, so it is no answer.
        let count = |k: &str| {
            v["usage"][k]
                .as_u64()
                .ok_or(EngineError::Failed(format!("the answer has no usage.{k}")))
        };
        Ok(Answer {
            text: text.into(),
            tokens_in: count("prompt_tokens")?,
            tokens_out: count("completion_tokens")?,
            receipt: None,
            session: 0,
        })
    }
}
