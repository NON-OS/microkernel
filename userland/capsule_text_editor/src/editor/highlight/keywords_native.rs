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

//! The compiled languages' half of the keyword union: Rust, C and C++,
//! and Go. Kept apart from the scripting half so each list reads whole.

/// Whether `w` is one of these keywords.
pub(super) fn is(w: &[u8]) -> bool {
    matches!(
        w,
        b"fn"
            | b"let"
            | b"mut"
            | b"const"
            | b"static"
            | b"pub"
            | b"use"
            | b"mod"
            | b"struct"
            | b"enum"
            | b"trait"
            | b"impl"
            | b"where"
            | b"match"
            | b"as"
            | b"dyn"
            | b"move"
            | b"ref"
            | b"crate"
            | b"super"
            | b"self"
            | b"Self"
            | b"if"
            | b"else"
            | b"for"
            | b"while"
            | b"loop"
            | b"break"
            | b"continue"
            | b"return"
            | b"in"
            | b"do"
            | b"switch"
            | b"case"
            | b"default"
            | b"goto"
            | b"void"
            | b"int"
            | b"char"
            | b"long"
            | b"short"
            | b"float"
            | b"double"
            | b"bool"
            | b"unsigned"
            | b"signed"
            | b"sizeof"
            | b"typedef"
            | b"union"
            | b"volatile"
            | b"register"
            | b"extern"
            | b"inline"
            | b"go"
            | b"func"
            | b"defer"
            | b"chan"
            | b"map"
            | b"range"
            | b"select"
    )
}
