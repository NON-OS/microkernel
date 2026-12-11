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
//! What the reference pattern makes of each text, from the `regex`
//! module (the engine the patterns were written for): (text, the words of Qwen2,
//! Llama 3 words).

#[rustfmt::skip]
pub const CASES: &[(&str, &[&str], &[&str])] = &[
    ("Hello, world!", &["Hello", ",", " world", "!"], &["Hello", ",", " world", "!"]),
    ("I'll've been 'RE there", &["I", "'ll", "'ve", " been", " '", "RE", " there"], &["I", "'ll", "'ve", " been", " '", "RE", " there"]),
    ("x'sy 'd'D''", &["x", "'s", "y", " '", "d", "'D", "''"], &["x", "'s", "y", " '", "d", "'D", "''"]),
    ("12345678 3.14159", &["1", "2", "3", "4", "5", "6", "7", "8", " ", "3", ".", "1", "4", "1", "5", "9"], &["123", "456", "78", " ", "3", ".", "141", "59"]),
    ("a\n\nb \n c  \n\n  d", &["a", "\n\n", "b", " \n", " c", "  \n\n", " ", " d"], &["a", "\n\n", "b", " \n", " c", "  \n\n", " ", " d"]),
    ("\r\r\n\t x", &["\r\r\n", "\t", " x"], &["\r\r\n", "\t", " x"]),
    ("f      g", &["f", "     ", " g"], &["f", "     ", " g"]),
    ("tail   ", &["tail", "   "], &["tail", "   "]),
    ("  lead", &[" ", " lead"], &[" ", " lead"]),
    ("\t(x)", &["\t", "(x", ")"], &["\t", "(x", ")"]),
    (" ((x))\n\n", &[" ((", "x", "))\n\n"], &[" ((", "x", "))\n\n"]),
    ("\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}", &["\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}"], &["\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}"]),
    ("caf\u{e9} na\u{ef}ve", &["caf\u{e9}", " na\u{ef}ve"], &["caf\u{e9}", " na\u{ef}ve"]),
    ("\u{3a9}\u{2248}\u{3c0} \u{bd} \u{b2}\u{b3} \u{216b}", &["\u{3a9}", "\u{2248}\u{3c0}", " ", "\u{bd}", " ", "\u{b2}", "\u{b3}", " ", "\u{216b}"], &["\u{3a9}", "\u{2248}\u{3c0}", " ", "\u{bd}", " ", "\u{b2}\u{b3}", " ", "\u{216b}"]),
    ("fn main() {\n    let x = 1;\n}\n", &["fn", " main", "()", " {\n", "   ", " let", " x", " =", " ", "1", ";\n", "}\n"], &["fn", " main", "()", " {\n", "   ", " let", " x", " =", " ", "1", ";\n", "}\n"]),
    ("emoji \u{1f44d}\u{1f3fd} ok", &["emoji", " \u{1f44d}\u{1f3fd}", " ok"], &["emoji", " \u{1f44d}\u{1f3fd}", " ok"]),
    ("nbsp\u{a0}here\u{3000}x", &["nbsp", "\u{a0}here", "\u{3000}x"], &["nbsp", "\u{a0}here", "\u{3000}x"]),
    ("a\u{2003}\u{2003}b", &["a", "\u{2003}", "\u{2003}b"], &["a", "\u{2003}", "\u{2003}b"]),
    ("!!!\r\n\r\nyes", &["!!!\r\n\r\n", "yes"], &["!!!\r\n\r\n", "yes"]),
    ("'", &["'"], &["'"]),
    (" ", &[" "], &[" "]),
    ("\n", &["\n"], &["\n"]),
];
