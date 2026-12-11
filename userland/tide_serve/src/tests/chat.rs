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
//! The agents' request reads as they write it, and the answer has the
//! fields they read: the content and the token counts.

use crate::chat::{answer, parse, split_reasoning, Reply};
use serde_json::Value;

#[test]
fn the_agents_request() {
    let body = br#"{"messages":[{"role":"system","content":"Be brief."},{"role":"user","content":"Hi"}],
        "max_tokens":64,"temperature":0.2,"seed":7,"cache_prompt":false,"stop":["<|im_end|>","END"]}"#;
    let a = parse(body).unwrap();
    assert_eq!(a.messages, [("system".into(), "Be brief.".into()), ("user".into(), "Hi".into())]);
    assert_eq!((a.max_tokens, a.temperature, a.seed), (Some(64), 0.2, 7));
    assert_eq!(a.stop, ["<|im_end|>", "END"]);
    let nulls = parse(br#"{"messages":[],"seed":null,"temperature":null,"stop":null}"#).unwrap();
    assert_eq!((nulls.temperature, nulls.seed, nulls.stop.len()), (0.8, 0, 0));
    let bare = parse(br#"{"messages":[],"stop":"X"}"#).unwrap();
    assert_eq!(
        (bare.max_tokens, bare.temperature, bare.seed, bare.stop),
        (None, 0.8, 0, vec!["X".to_string()])
    );
    for bad in [
        &b"{}"[..],
        b"not json",
        br#"{"messages":[{"role":"user"}]}"#,
        br#"{"messages":[],"temperature":-1}"#,
        br#"{"messages":[],"temperature":"hot"}"#,
        br#"{"messages":[],"seed":"seven"}"#,
        br#"{"messages":[],"max_tokens":-4}"#,
        br#"{"messages":[],"stop":["END",3]}"#,
        br#"{"messages":[],"stop":5}"#,
    ] {
        assert!(parse(bad).is_err());
    }
}

#[test]
fn the_answer() {
    let r = Reply {
        text: "Hello \"you\"".into(),
        reasoning: String::new(),
        prompt_tokens: 12,
        completion_tokens: 3,
        finish: "stop",
        record: None,
    };
    let v: Value = serde_json::from_slice(&answer(&r, "m.gguf")).unwrap();
    assert!(v.get("inference_record").is_none(), "no record kept, none named");
    assert_eq!(v["choices"][0]["message"]["content"], "Hello \"you\"");
    assert_eq!(v["choices"][0]["finish_reason"], "stop");
    assert_eq!(
        (v["usage"]["prompt_tokens"].as_u64(), v["usage"]["completion_tokens"].as_u64()),
        (Some(12), Some(3))
    );
}

#[test]
fn thinking_apart_from_the_answer() {
    let s = |t: &str| split_reasoning(t);
    assert_eq!(s("<think>\n\n</think>\n\n2 + 2 = 4."), ("2 + 2 = 4.".into(), String::new()));
    assert_eq!(s("<think>sum it</think>4"), ("4".into(), "sum it".into()));
    assert_eq!(s("<think>still going"), (String::new(), "still going".into()));
    assert_eq!(s("4 <think>x</think>"), ("4 <think>x</think>".into(), String::new()));
    let r = Reply {
        text: "4".into(),
        reasoning: "sum it".into(),
        prompt_tokens: 1,
        completion_tokens: 1,
        finish: "stop",
        record: Some("ab".repeat(32)),
    };
    let v: Value = serde_json::from_slice(&answer(&r, "m")).unwrap();
    assert_eq!(v["choices"][0]["message"]["reasoning_content"], "sum it");
    assert_eq!(v["inference_record"], "ab".repeat(32));
}
