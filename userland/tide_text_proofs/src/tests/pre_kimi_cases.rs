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
//! How llama.cpp splits each text with its `kimi-k2` handler, as
//! userland/tide_text_proofs/pre_kimi_cases.py renders it: (text,
//! pieces). Written by that script; do not edit.

#[rustfmt::skip]
pub const CASES: &[(&str, &[&str])] = &[
    ("Hello, world!", &["Hello", ",", " world", "!"]),
    ("User: Write a C function.\u{a}\u{a}Assistant:", &["User", ":", " Write", " a", " C", " function", ".\u{a}\u{a}", "Assistant", ":"]),
    ("x = 12345678 + 67;", &["x", " =", " ", "123", "456", "78", " +", " ", "67", ";"]),
    ("  trailing   ", &[" ", " trailing", "   "]),
    ("a\u{d}\u{a}b\u{d}c", &["a", "\u{d}\u{a}", "b", "\u{d}", "c"]),
    ("line one\u{a}\u{a}  indented\u{a}", &["line", " one", "\u{a}\u{a}", " ", " indented", "\u{a}"]),
    ("\u{3a9}\u{3bc}\u{3ad}\u{3b3}\u{3b1} \u{416}\u{443}\u{43a} caf\u{e9} cafe\u{301}", &["\u{3a9}\u{3bc}\u{3ad}\u{3b3}\u{3b1}", " \u{416}\u{443}\u{43a}", " caf\u{e9}", " cafe", "\u{301}"]),
    ("\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}\u{3001}\u{4e2d}\u{6587}\u{3002}", &["\u{65e5}\u{672c}\u{8a9e}", "\u{306e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}", "\u{3001}", "\u{4e2d}\u{6587}", "\u{3002}"]),
    ("\u{d55c}\u{ad6d}\u{c5b4} \u{bb38}\u{c7a5}", &["\u{d55c}\u{ad6d}\u{c5b4}", " \u{bb38}\u{c7a5}"]),
    ("full\u{3000}width\u{ff01}\u{ff21}\u{ff3a}", &["full", "\u{3000}width", "\u{ff01}\u{ff21}\u{ff3a}"]),
    ("\u{2018}quoted\u{2019} \u{201c}yes\u{201d}", &["\u{2018}quoted", "\u{2019}", " \u{201c}", "yes", "\u{201d}"]),
    ("g\u{2003}\u{2003}h", &["g", "\u{2003}", "\u{2003}h"]),
    ("nbsp\u{a0}$x", &["nbsp", "\u{a0}", "$x"]),
    ("next\u{85}line", &["next", "\u{85}line"]),
    ("\u{661}\u{662}\u{663}\u{664} \u{bd}\u{2167}", &["\u{661}\u{662}\u{663}", "\u{664}", " ", "\u{bd}\u{2167}"]),
    ("emoji \u{1f44d} ok", &["emoji", " \u{1f44d}", " ok"]),
    ("Kelvin \u{212a} and \u{2126}", &["Kelvin", " \u{212a}", " and", " \u{2126}"]),
    ("it's 'quoted' .NET #include <stdio.h>", &["it's", " '", "quoted", "'", " .", "NET", " #", "include", " <", "stdio", ".h", ">"]),
    ("fn main() { println!(\u{22}{}\u{22}, a_b); }", &["fn", " main", "()", " {", " println", "!(\u{22}{}\u{22},", " a", "_b", ");", " }"]),
    ("$100 + 5% = \u{20ac}105\u{a}", &["$", "100", " +", " ", "5", "%", " =", " \u{20ac}", "105", "\u{a}"]),
    ("\u{939}\u{93f}\u{928}\u{94d}\u{926}\u{940} \u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}\u{629}", &["\u{939}", "\u{93f}\u{928}", "\u{94d}\u{926}", "\u{940}", " \u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}\u{629}"]),
    ("tab\u{9}and\u{b}vertical\u{c}feed", &["tab", "\u{9}and", "\u{b}vertical", "\u{c}feed"]),
    ("a\u{200b}b\u{200d}c\u{ad}x", &["a", "\u{200b}b", "\u{200d}c", "\u{ad}x"]),
    ("\u{2460}\u{2461} \u{b2}\u{b3} x\u{b2}", &["\u{2460}\u{2461}", " ", "\u{b2}\u{b3}", " x", "\u{b2}"]),
    ("...!!!\u{a}\u{a}???", &["...!!!\u{a}\u{a}", "???"]),
    (" \u{a} \u{a}", &[" \u{a} \u{a}"]),
    ("\u{4e2d}\u{6587}English\u{6df7}\u{5408}", &["\u{4e2d}\u{6587}", "English", "\u{6df7}\u{5408}"]),
    ("I'm SHE'LL we've don'T", &["I'm", " SHE'LL", " we've", " don'T"]),
    ("\u{e9}\u{301}\u{301}x \u{301}abc", &["\u{e9}", "\u{301}\u{301}", "x", " \u{301}", "abc"]),
    ("\u{20000}\u{20001} \u{f900}", &["\u{20000}\u{20001}", " ", "\u{f900}"]),
];
