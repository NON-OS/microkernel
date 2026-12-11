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

//! The Qwen2 pre-tokenizer splits as the expression of the model does: each
//! expected split was made by the regex module of Python with that expression.

use agent_tokens::pre::qwen2;

const CASES: &[(&str, &[&str])] = &[
    ("hello  world", &["hello", " ", " world"]),
    ("a   b\n\n  c", &["a", "  ", " b", "\n\n", " ", " c"]),
    (
        "it's I'M we'll they'd YOU'RE",
        &["it", "'s", " I", "'M", " we", "'ll", " they", "'d", " YOU", "'RE"],
    ),
    (
        "x = 12345 + 0.5e-3",
        &["x", " =", " ", "1", "2", "3", "4", "5", " +", " ", "0", ".", "5", "e", "-", "3"],
    ),
    ("  leading", &[" ", " leading"]),
    ("trailing   ", &["trailing", "   "]),
    ("tabs\tand\r\nCRLF\r\n\r\n", &["tabs", "\tand", "\r\n", "CRLF", "\r\n\r\n"]),
    ("naïve café — “quotes” 日本語", &["naïve", " café", " —", " “", "quotes", "”", " 日本語"]),
    (
        "def f(x):\n    return x**2  # square\n\n\n",
        &[
            "def", " f", "(x", "):\n", "   ", " return", " x", "**", "2", " ", " #", " square",
            "\n\n\n",
        ],
    ),
    ("''''", &["''''"]),
    ("émigré's", &["émigré", "'s"]),
    ("   \n   x", &["   \n", "  ", " x"]),
    ("(word) [1,2]", &["(word", ")", " [", "1", ",", "2", "]"]),
    ("a\n\n\n b", &["a", "\n\n\n", " b"]),
    ("", &[]),
];

#[test]
fn each_split_is_the_expressions() {
    for (text, want) in CASES {
        assert_eq!(qwen2(text), *want, "{text:?}");
    }
}

#[test]
fn the_pieces_are_the_text() {
    for (text, _) in CASES {
        assert_eq!(qwen2(text).concat(), *text);
    }
}
