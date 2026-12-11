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
//! The prompts the wave benches give their sessions: one chat prompt with
//! one word changed, so no two sessions are alike.

use tide_engine::forward::Row;

/// "<|im_start|>user\nWrite a C function that reverses a string in
/// place.<|im_end|>\n<|im_start|>assistant\n" in the tokens of Qwen; the sixth
/// token, the word after "Write a", is what each session changes.
pub const PROMPT: [u32; 20] = [
    151644, 872, 198, 7985, 264, 356, 729, 429, 17431, 288, 264, 914, 304, 1992, 13, 151645, 198,
    151644, 77091, 198,
];
pub const WORDS: [u32; 8] = [356, 13027, 33789, 12914, 4583, 22592, 23670, 38979];

/// Each session prompt as rows of one prefill wave, its tokens, and the
/// row of the last token of each session, whose logits give its first token.
pub fn prefill(sessions: usize) -> (Vec<Row>, Vec<u32>, Vec<usize>) {
    let (mut rows, mut tokens, mut last) = (Vec::new(), Vec::new(), Vec::new());
    for s in 0..sessions {
        for (pos, tok) in PROMPT.iter().enumerate() {
            rows.push(Row { slot: s, pos });
            tokens.push(if pos == 5 {
                WORDS[s % WORDS.len()] + (s / WORDS.len()) as u32
            } else {
                *tok
            });
        }
        last.push(rows.len() - 1);
    }
    (rows, tokens, last)
}

/// The `i`-th of the workloads' chat requests in words: distinct for
/// every i, a function to write in some language.
pub fn request(i: usize) -> String {
    const LANGS: [&str; 6] = ["C", "Rust", "Python", "Go", "Java", "Haskell"];
    const TASKS: [&str; 8] = [
        "reverses a string in place",
        "returns the n-th Fibonacci number",
        "checks whether a number is prime",
        "merges two sorted arrays",
        "counts the words in a line",
        "parses an unsigned decimal integer",
        "finds the largest element of a list",
        "removes duplicate characters from a string",
    ];
    let (l, t) = (LANGS[i % LANGS.len()], TASKS[(i / LANGS.len()) % TASKS.len()]);
    let round = i / (LANGS.len() * TASKS.len());
    match round {
        0 => format!("Write a {l} function that {t}."),
        r => format!("Write a {l} function that {t}, version {r}."),
    }
}

/// Requests `first..first + n` as chat prompts in the template of the model and
/// tokens.
pub fn chat(g: &tide_engine::gguf::Gguf, first: usize, n: usize) -> Result<Vec<Vec<u32>>, String> {
    let t = tide_text::Tokenizer::read(g).map_err(|e| format!("tokenizer: {e:?}"))?;
    let jinja = g.str(b"tokenizer.chat_template").map_err(|_| "no chat template".to_string())?;
    let tmpl = tide_text::Template::detect(&String::from_utf8_lossy(jinja))
        .map_err(|e| format!("template: {e:?}"))?;
    Ok((first..first + n)
        .map(|i| {
            let ask = request(i);
            t.encode(&tmpl.render(&[tide_text::Message { role: "user", text: &ask }], true))
        })
        .collect())
}
