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
//! The chat request and answer as llama.cpp server reads and writes them
//! at /v1/chat/completions, the fields the agents use.

use serde_json::{json, Value};

#[derive(Debug, PartialEq)]
pub struct ChatAsk {
    /// (role, content), in order.
    pub messages: Vec<(String, String)>,
    pub max_tokens: Option<u32>,
    pub temperature: f64,
    pub seed: u64,
    /// Texts that end the answer where they first appear; not included.
    pub stop: Vec<String>,
}

/// An optional field: None when absent or null, the value of `read` when it
/// reads, and a refusal naming the field when it is there as another type.
fn optional<T>(
    v: &Value,
    key: &str,
    read: impl Fn(&Value) -> Option<T>,
) -> Result<Option<T>, String> {
    match &v[key] {
        Value::Null => Ok(None),
        x => read(x).map(Some).ok_or_else(|| format!("{key} has the wrong type")),
    }
}

pub fn parse(body: &[u8]) -> Result<ChatAsk, String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    let messages = v["messages"]
        .as_array()
        .ok_or("no messages")?
        .iter()
        .map(|m| match (m["role"].as_str(), m["content"].as_str()) {
            (Some(r), Some(c)) => Ok((r.to_string(), c.to_string())),
            _ => Err("a message needs a role and text content".to_string()),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let stop = match &v["stop"] {
        Value::Null => Vec::new(),
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => a
            .iter()
            .map(|s| s.as_str().map(String::from).ok_or("stop holds a non-text"))
            .collect::<Result<_, _>>()?,
        _ => return Err("stop has the wrong type".into()),
    };
    // the defaults of llama.cpp when a field is absent.
    let temperature = optional(&v, "temperature", Value::as_f64)?.unwrap_or(0.8);
    if !(0.0..=8.0).contains(&temperature) {
        return Err("temperature out of range".into());
    }
    Ok(ChatAsk {
        messages,
        max_tokens: optional(&v, "max_tokens", Value::as_u64)?
            .map(|n| n.min(u32::MAX as u64) as u32),
        temperature,
        seed: optional(&v, "seed", Value::as_u64)?.unwrap_or(0),
        stop,
    })
}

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
