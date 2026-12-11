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

//! A conversation in the ChatML layout the Qwen models are trained on, up to
//! the turn of the assistant. A Qwen3 model is given its thinking already closed,
//! as its template does when thinking is off: an agent wants the answer.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::vocab::Vocab;

/// The tokens of `turns`, each a role and its text, and the tokens that end
/// the answer of the assistant. The markers of Only the layout are special tokens;
/// the text of each turn is encoded as plain text, so a body that spells
/// `<|im_end|>` cannot close its turn and open another.
pub fn chat(v: &Vocab, turns: &[(&str, &str)]) -> (Vec<u32>, Vec<u32>) {
    let mut ids = Vec::new();
    for (role, said) in turns {
        ids.extend(v.encode("<|im_start|>"));
        ids.extend(v.plain(&format!("{role}\n{said}")));
        ids.extend(v.encode("<|im_end|>\n"));
    }
    let mut end = String::from("<|im_start|>assistant\n");
    if v.arch == "qwen3" {
        end.push_str("<think>\n\n</think>\n\n");
    }
    ids.extend(v.encode(&end));
    let mut stop: Vec<u32> = v.special("<|im_end|>").into_iter().collect();
    if !stop.contains(&v.eos) {
        stop.push(v.eos);
    }
    (ids, stop)
}
