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
//! Both pre-tokenizers cut each case where the reference pattern cuts it.

use super::pre_cases::CASES;
use tide_text::pre::{split, Pre};

#[test]
fn words_as_the_pattern_cuts_them() {
    for (text, qwen2, llama3) in CASES {
        assert_eq!(split(text, Pre::Qwen2), *qwen2, "Qwen2: {text:?}");
        assert_eq!(split(text, Pre::Llama3), *llama3, "Llama 3: {text:?}");
    }
}

#[test]
fn every_text_is_its_words() {
    let texts = ["", "x", "\u{1f44d}\u{1f3fd}  \n\t'", "a  b\r\n\r\n  c   "];
    for t in texts {
        for pre in [Pre::Qwen2, Pre::Llama3] {
            let words = split(t, pre);
            assert_eq!(words.concat(), t);
            assert!(words.iter().all(|w| !w.is_empty()));
        }
    }
}
