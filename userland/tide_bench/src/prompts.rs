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
