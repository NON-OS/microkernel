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
//! The chat answer as the server of llama.cpp writes it at
//! /v1/chat/completions, its reasoning parted from its text, and an error.

use serde_json::json;

pub struct Reply {
    pub text: String,
    /// What the model thought before answering, in its `<think>` block.
    pub reasoning: String,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    /// "stop" when the model ended its turn or met a stop text, "length"
    /// when it ran out of tokens.
    pub finish: &'static str,
    /// The BLAKE3 digest, in hex, of the inference record of the request, when
    /// the server keeps records: proof by re-execution of this answer.
    pub record: Option<String>,
}

/// The answer and the thinking before it, as llama.cpp server parts
/// them: a `<think>` block opening the text is the reasoning, and an
/// unclosed one is all reasoning.
pub fn split_reasoning(text: &str) -> (String, String) {
    let Some(rest) = text.trim_start().strip_prefix("<think>") else {
        return (text.to_string(), String::new());
    };
    match rest.split_once("</think>") {
        Some((thought, answer)) => (answer.trim_start().to_string(), thought.trim().to_string()),
        None => (String::new(), rest.trim().to_string()),
    }
}

pub fn answer(r: &Reply, model: &str) -> Vec<u8> {
    let mut message = json!({"role": "assistant", "content": r.text});
    if !r.reasoning.is_empty() {
        message["reasoning_content"] = json!(r.reasoning);
    }
    let mut answer = json!({
        "object": "chat.completion",
        "model": model,
        "choices": [{
            "index": 0,
            "message": message,
            "finish_reason": r.finish,
        }],
        "usage": {
            "prompt_tokens": r.prompt_tokens,
            "completion_tokens": r.completion_tokens,
            "total_tokens": r.prompt_tokens + r.completion_tokens,
        },
    });
    if let Some(d) = &r.record {
        answer["inference_record"] = json!(d);
    }
    answer.to_string().into_bytes()
}

pub fn error(why: &str) -> Vec<u8> {
    json!({"error": {"message": why}}).to_string().into_bytes()
}
