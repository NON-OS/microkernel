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

use crate::chat::{answer, parse, Reply};
use serde_json::Value;

#[test]
fn the_agents_request() {
    let body = br#"{"messages":[{"role":"system","content":"Be brief."},{"role":"user","content":"Hi"}],
        "max_tokens":64,"temperature":0.2,"seed":7,"cache_prompt":false,"stop":["<|im_end|>","END"]}"#;
    let a = parse(body).unwrap();
    assert_eq!(a.messages, [("system".into(), "Be brief.".into()), ("user".into(), "Hi".into())]);
    assert_eq!((a.max_tokens, a.temperature, a.seed), (Some(64), 0.2, 7));
    assert_eq!(a.stop, ["<|im_end|>", "END"]);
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
    ] {
        assert!(parse(bad).is_err());
    }
}

#[test]
fn the_answer() {
    let r = Reply {
        text: "Hello \"you\"".into(),
        prompt_tokens: 12,
        completion_tokens: 3,
        finish: "stop",
    };
    let v: Value = serde_json::from_slice(&answer(&r, "m.gguf")).unwrap();
    assert_eq!(v["choices"][0]["message"]["content"], "Hello \"you\"");
    assert_eq!(v["choices"][0]["finish_reason"], "stop");
    assert_eq!(
        (v["usage"]["prompt_tokens"].as_u64(), v["usage"]["completion_tokens"].as_u64()),
        (Some(12), Some(3))
    );
}
