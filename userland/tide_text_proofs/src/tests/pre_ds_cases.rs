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
//! What the split of llama.cpp, run with the six patterns of DeepSeek, makes of
//! each text: (text, pieces).

#[rustfmt::skip]
pub const CASES: &[(&str, &[&str])] = &[
    ("Hello, world!", &["Hello", ",", " world", "!"]),
    ("User: Write a C function.\n\nAssistant:", &["User", ":", " Write", " a", " C", " function", ".", "\n", "\n", "Assistant", ":"]),
    ("x = 12345 + 67;", &["x", " =", " ", "12345", " +", " ", "67", ";"]),
    ("  trailing   ", &[" ", " trailing", "   "]),
    ("a\r\nb\rc", &["a", "\r", "\n", "b", "\r", "c"]),
    ("\u{3a9}\u{3bc}\u{3ad}\u{3b3}\u{3b1} \u{416}\u{443}\u{43a} caf\u{e9}", &["\u{3a9}\u{3bc}\u{3ad}\u{3b3}\u{3b1}", " \u{416}\u{443}\u{43a}", " caf", "\u{e9}"]),
    ("\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}\u{3001}\u{4e2d}\u{6587}\u{3002}", &["\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}", "\u{3001}", "\u{4e2d}\u{6587}", "\u{3002}"]),
    ("\u{d55c}\u{ad6d}\u{c5b4} \u{bb38}\u{c7a5}", &["\u{d55c}\u{ad6d}\u{c5b4}", " ", "\u{bb38}\u{c7a5}"]),
    ("full\u{3000}width\u{ff01}\u{ff21}\u{ff3a}", &["full", "\u{3000}width", "\u{ff01}", "\u{ff21}\u{ff3a}"]),
    ("\u{2018}quoted\u{2019} \u{201c}yes\u{201d}", &["\u{2018}", "quoted", "\u{2019}", " ", "\u{201c}", "yes", "\u{201d}"]),
    ("g\u{2003}\u{2003}h", &["g", "\u{2003}", "\u{2003}h"]),
    ("nbsp\u{a0}$x", &["nbsp", "\u{a0}$", "x"]),
    ("next\u{85}line", &["next", "\u{85}line"]),
    ("\u{661}\u{662}\u{663} \u{bd}\u{2167}", &["\u{661}\u{662}\u{663}", " ", "\u{bd}", "\u{2167}"]),
    ("emoji \u{1f44d} ok", &["emoji", " \u{1f44d}", " ok"]),
    ("Kelvin \u{212a} and \u{2126}", &["Kelvin", " ", "\u{212a}", " and", " ", "\u{2126}"]),
];
