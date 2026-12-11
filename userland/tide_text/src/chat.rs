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
//! A conversation as the text a model was trained on, in the template its
//! file names, rendered as llama.cpp built-in templates render it.

use crate::marked::Marked;
use crate::TextError;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    /// Qwen `<|im_start|>role ... <|im_end|>`.
    ChatMl,
    Llama3,
    /// DeepSeek-V2 `User: ... Assistant:`.
    DeepSeek2,
    /// DeepSeek-V3 and R1 `<｜User｜>...<｜Assistant｜>`.
    DeepSeek3,
    /// Kimi K2: `<|im_user|>user<|im_middle|>...<|im_end|>`.
    KimiK2,
}

pub struct Message<'a> {
    pub role: &'a str,
    pub text: &'a str,
}

const USER3: &str = "<\u{FF5C}User\u{FF5C}>";
const ASSISTANT3: &str = "<\u{FF5C}Assistant\u{FF5C}>";
const END3: &str = "<\u{FF5C}end\u{2581}of\u{2581}sentence\u{FF5C}>";
const KIMI_ASK: &str = "<|im_assistant|>assistant<|im_middle|>";

/// What opens a Kimi K2 message of `role`; nothing for a role llama.cpp
/// does not name, though its text and end are written all the same.
fn kimi_head(role: &str) -> &'static str {
    match role {
        "system" => "<|im_system|>system<|im_middle|>",
        "user" => "<|im_user|>user<|im_middle|>",
        "assistant" => KIMI_ASK,
        "tool" => "<|im_system|>tool<|im_middle|>",
        _ => "",
    }
}

impl Template {
    /// The template a file Jinja `tokenizer.chat_template` is, told by
    /// the markers llama.cpp tells it by.
    pub fn detect(jinja: &str) -> Result<Template, TextError> {
        let has = |s: &str| jinja.contains(s);
        if has("<|im_start|>") {
            Ok(Template::ChatMl)
        } else if has("<|start_header_id|>") && has("<|end_header_id|>") {
            Ok(Template::Llama3)
        } else if has("'Assistant: ' + message['content'] + eos_token") {
            Ok(Template::DeepSeek2)
        } else if has(ASSISTANT3) && has(USER3) && has(END3) {
            Ok(Template::DeepSeek3)
        } else if has(KIMI_ASK) {
            Ok(Template::KimiK2)
        } else {
            Err(TextError::Unknown)
        }
    }

    /// The conversation text, and when `ask` the opening of the
    /// assistant reply.
    pub fn render(self, messages: &[Message], ask: bool) -> String {
        self.render_marked(messages, ask).0
    }

    /// `render`, with the byte range of every role and message text in it:
    /// what a speaker wrote, which `Tokenizer::encode_marked` never reads as
    /// a template token.
    pub fn render_marked(self, messages: &[Message], ask: bool) -> (String, Vec<Range<usize>>) {
        let mut m = Marked::default();
        for msg in messages {
            let (r, text) = (msg.role, msg.text);
            match (self, r) {
                (Template::ChatMl, r) => m.put(&["<|im_start|>", "\n", "<|im_end|>\n"], r, text),
                (Template::Llama3, r) => {
                    let t = text.trim_matches(|c: char| c.is_ascii_whitespace());
                    m.put(&["<|start_header_id|>", "<|end_header_id|>\n\n", "<|eot_id|>"], r, t)
                }
                (Template::DeepSeek2 | Template::DeepSeek3, "system") => m.say("", text, "\n\n"),
                (Template::DeepSeek2, "user") => m.say("User: ", text, "\n\n"),
                (Template::DeepSeek2, "assistant") => m.say("Assistant: ", text, END3),
                (Template::DeepSeek3, "user") => m.say(USER3, text, ""),
                (Template::DeepSeek3, "assistant") => m.say(ASSISTANT3, text, END3),
                (Template::KimiK2, r) => m.say(kimi_head(r), text, "<|im_end|>"),
                _ => {}
            }
        }
        if ask {
            m.s += match self {
                Template::ChatMl => "<|im_start|>assistant\n",
                Template::Llama3 => "<|start_header_id|>assistant<|end_header_id|>\n\n",
                Template::DeepSeek2 => "Assistant:",
                Template::DeepSeek3 => ASSISTANT3,
                Template::KimiK2 => KIMI_ASK,
            };
        }
        (m.s, m.plain)
    }
}
