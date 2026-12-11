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

use crate::TextError;
use alloc::string::String;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    /// Qwen `<|im_start|>role ... <|im_end|>`.
    ChatMl,
    Llama3,
    /// DeepSeek-V2 `User: ... Assistant:`.
    DeepSeek2,
    /// DeepSeek-V3 and R1 `<｜User｜>...<｜Assistant｜>`.
    DeepSeek3,
}

pub struct Message<'a> {
    pub role: &'a str,
    pub text: &'a str,
}

const USER3: &str = "<\u{FF5C}User\u{FF5C}>";
const ASSISTANT3: &str = "<\u{FF5C}Assistant\u{FF5C}>";
const END3: &str = "<\u{FF5C}end\u{2581}of\u{2581}sentence\u{FF5C}>";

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
        } else {
            Err(TextError::Unknown)
        }
    }

    /// The conversation text, and when `ask` the opening of the
    /// assistant reply.
    pub fn render(self, messages: &[Message], ask: bool) -> String {
        let mut s = String::new();
        for m in messages {
            match (self, m.role) {
                (Template::ChatMl, r) => {
                    s += &alloc::format!("<|im_start|>{r}\n{}<|im_end|>\n", m.text)
                }
                (Template::Llama3, r) => {
                    let t = m.text.trim_matches(|c: char| c.is_ascii_whitespace());
                    s +=
                        &alloc::format!("<|start_header_id|>{r}<|end_header_id|>\n\n{t}<|eot_id|>");
                }
                (Template::DeepSeek2 | Template::DeepSeek3, "system") => {
                    s += &alloc::format!("{}\n\n", m.text)
                }
                (Template::DeepSeek2, "user") => s += &alloc::format!("User: {}\n\n", m.text),
                (Template::DeepSeek2, "assistant") => {
                    s += &alloc::format!("Assistant: {}{END3}", m.text)
                }
                (Template::DeepSeek3, "user") => s += &alloc::format!("{USER3}{}", m.text),
                (Template::DeepSeek3, "assistant") => {
                    s += &alloc::format!("{ASSISTANT3}{}{END3}", m.text)
                }
                _ => {}
            }
        }
        if ask {
            s += match self {
                Template::ChatMl => "<|im_start|>assistant\n",
                Template::Llama3 => "<|start_header_id|>assistant<|end_header_id|>\n\n",
                Template::DeepSeek2 => "Assistant:",
                Template::DeepSeek3 => ASSISTANT3,
            };
        }
        s
    }
}
