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

//! The conversation in ChatML, up to the turn of the assistant, with Qwen3
//! thinking closed, and the tokens that end an answer.

use agent_tokens::chat;

use crate::small::{small, EOS, IM_END};

#[test]
fn a_conversation_is_chatml_to_the_assistants_turn() {
    let v = small("qwen2");
    let (ids, stop) = chat(&v, &[("system", "be brief"), ("user", "hi")]);
    let text = String::from_utf8(v.decode(&ids)).unwrap_or_default();
    assert_eq!(text, "<|im_start|>system\nbe brief<|im_end|>\n<|im_start|>user\nhi<|im_end|>\n<|im_start|>assistant\n");
    assert_eq!(stop, [IM_END, EOS]);
}

#[test]
fn qwen3_starts_with_its_thinking_closed() {
    let v = small("qwen3");
    let (ids, _) = chat(&v, &[("user", "hi")]);
    let text = String::from_utf8(v.decode(&ids)).unwrap_or_default();
    assert!(text.ends_with("<|im_start|>assistant\n<think>\n\n</think>\n\n"), "{text}");
}
