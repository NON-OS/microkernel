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

//! Syntax colouring: the token kinds, the colour each paints in under a
//! theme, and the keyword test the lexer (`lex.rs`) asks. The keyword
//! union lives in two files, one per family of languages.

mod keywords_native;
mod keywords_script;
mod lex;

pub use lex::classify;

use super::theme::Theme;

#[derive(Clone, Copy, PartialEq)]
pub enum Tok {
    Text,
    Keyword,
    String,
    Comment,
    Number,
    Type,
    Function,
}

/// The colour `t` paints in under `th`.
pub fn color(th: &Theme, t: Tok) -> u32 {
    match t {
        Tok::Text => th.foreground,
        Tok::Keyword => th.syn_keyword,
        Tok::String => th.syn_string,
        Tok::Comment => th.syn_comment,
        Tok::Function => th.syn_function,
        Tok::Number => th.syn_number,
        Tok::Type => th.syn_type,
    }
}

// Union of keywords across Rust, C/C++, JS/TS, Python, Go, shell and a few
// more. Broad on purpose: highlighting a keyword that a given language does not
// use is harmless; missing common ones is what looks amateur.
fn is_keyword(w: &[u8]) -> bool {
    keywords_native::is(w) || keywords_script::is(w)
}
