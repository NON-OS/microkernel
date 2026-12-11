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
//! Each template renders a conversation as llama.cpp built-in template
//! does, and is told from the Jinja of a file by the same markers.

use tide_text::{Message, Template, TextError};

const TALK: [Message; 3] = [
    Message { role: "system", text: "Be brief." },
    Message { role: "user", text: " Hi \n" },
    Message { role: "assistant", text: "Hello." },
];

#[test]
fn renders() {
    let r = |t: Template| t.render(&TALK, true);
    assert_eq!(
        r(Template::ChatMl),
        "<|im_start|>system\nBe brief.<|im_end|>\n<|im_start|>user\n Hi \n<|im_end|>\n\
         <|im_start|>assistant\nHello.<|im_end|>\n<|im_start|>assistant\n"
    );
    assert_eq!(
        r(Template::Llama3),
        "<|start_header_id|>system<|end_header_id|>\n\nBe brief.<|eot_id|>\
         <|start_header_id|>user<|end_header_id|>\n\nHi<|eot_id|>\
         <|start_header_id|>assistant<|end_header_id|>\n\nHello.<|eot_id|>\
         <|start_header_id|>assistant<|end_header_id|>\n\n"
    );
    let end = "<\u{FF5C}end\u{2581}of\u{2581}sentence\u{FF5C}>";
    assert_eq!(
        r(Template::DeepSeek2),
        format!("Be brief.\n\nUser:  Hi \n\n\nAssistant: Hello.{end}Assistant:")
    );
    assert_eq!(
        r(Template::DeepSeek3),
        format!("Be brief.\n\n<\u{FF5C}User\u{FF5C}> Hi \n<\u{FF5C}Assistant\u{FF5C}>Hello.{end}<\u{FF5C}Assistant\u{FF5C}>")
    );
    assert_eq!(
        r(Template::KimiK2),
        "<|im_system|>system<|im_middle|>Be brief.<|im_end|>\
         <|im_user|>user<|im_middle|> Hi \n<|im_end|>\
         <|im_assistant|>assistant<|im_middle|>Hello.<|im_end|>\
         <|im_assistant|>assistant<|im_middle|>"
    );
    let other = [Message { role: "tool", text: "42" }, Message { role: "critic", text: "no" }];
    assert_eq!(
        Template::KimiK2.render(&other, false),
        "<|im_system|>tool<|im_middle|>42<|im_end|>no<|im_end|>"
    );
    assert!(!Template::ChatMl.render(&TALK[..2], false).ends_with("assistant\n"));
}

#[test]
fn detects() {
    let qwen = "{%- for message in messages %}{{'<|im_start|>' + message['role'] + '\\n'}}";
    assert_eq!(Template::detect(qwen), Ok(Template::ChatMl));
    let llama = "{{'<|start_header_id|>' + message['role'] + '<|end_header_id|>\\n\\n'}}";
    assert_eq!(Template::detect(llama), Ok(Template::Llama3));
    let v2 = "{{ 'Assistant: ' + message['content'] + eos_token }}";
    assert_eq!(Template::detect(v2), Ok(Template::DeepSeek2));
    let r1 = "{{'<\u{FF5C}User\u{FF5C}>'}}{{'<\u{FF5C}Assistant\u{FF5C}>'}}<\u{FF5C}end\u{2581}of\u{2581}sentence\u{FF5C}>";
    assert_eq!(Template::detect(r1), Ok(Template::DeepSeek3));
    let kimi = "{%- if role == 'assistant' -%}<|im_assistant|>assistant<|im_middle|>{%- endif -%}";
    assert_eq!(Template::detect(kimi), Ok(Template::KimiK2));
    assert_eq!(Template::detect("{{ messages }}"), Err(TextError::Unknown));
}
