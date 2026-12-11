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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
//! SmolLM cuts each case where the reference cuts it: every number
//! character alone, then the GPT-2 pattern over each run between them,
//! the expected words as the Python `regex` module gives them.

use tide_text::pre::{split, Pre};

const CASES: &[(&str, &[&str])] = &[
    (
        "Hello world, it\u{27}s 2026 and   I\u{27}m testing 12345!",
        &[
            "Hello", " world", ",", " it", "\u{27}s", " ", "2", "0", "2", "6", " and", "  ", " I",
            "'m", " testing", " ", "1", "2", "3", "4", "5", "!",
        ],
    ),
    (
        "We'RE here...\n\n  tabs\there?",
        &["We", "'", "RE", " here", "...", "\n\n ", " tabs", "\t", "here", "?"],
    ),
    (" ünïcödé ½ ²3 x+=1;", &[" ünïcödé", " ", "½", " ", "²", "3", " x", "+=", "1", ";"]),
    ("a  b\r\n\r\n  c   ", &["a", " ", " b", "\r\n\r\n ", " c", "   "]),
    ("'ll 'LL don't", &["'ll", " '", "LL", " don", "'t"]),
    ("  9 lives", &["  ", "9", " lives"]),
    ("x\n", &["x", "\n"]),
    ("\u{1f642} ok", &["\u{1f642}", " ok"]),
];

#[test]
fn smollm_words_as_the_reference_cuts_them() {
    for (text, words) in CASES {
        assert_eq!(split(text, Pre::SmolLm), *words, "{text:?}");
    }
}

#[test]
fn every_text_is_its_smollm_words() {
    for t in ["", "x", "\u{1f44d}\u{1f3fd}  \n\t'", "1 2  3\u{a0}\u{a0}x"] {
        let words = split(t, Pre::SmolLm);
        assert_eq!(words.concat(), t);
        assert!(words.iter().all(|w| !w.is_empty()));
    }
}
