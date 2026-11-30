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

//! The colour of every byte of the line being edited, from the shell's own
//! reading of it (`lex`) and the catalog: a command that exists, one that
//! names nothing, keywords, flags, quoted text, `$NAME`, operators,
//! redirects, and paths the host says exist.

use super::catalog::{Catalog, Kind};
use super::lex::{is_keyword, lex, Role, Tok};
use super::style::Style;
use alloc::vec;
use alloc::vec::Vec;

pub fn highlight(s: &[u8], cat: &dyn Catalog) -> Vec<Style> {
    let mut out = vec![Style::Plain; s.len()];
    let toks = lex(s);
    let mut k = 0;
    while k < toks.len() {
        let t = toks[k];
        let style = match t.tok {
            Tok::Sep | Tok::Pipe => Style::Operator,
            Tok::Redirect => Style::Redirect,
            Tok::Quoted { .. } => Style::Quoted,
            Tok::Word => word_style(&s[t.start..t.end], t.role, t.piped, cat),
        };
        // A command word glued to a quoted part (`ec"ho"`) is one word.
        let mut end = t.end;
        if t.role == Role::Command && t.tok == Tok::Word {
            let mut j = k + 1;
            while j < toks.len()
                && toks[j].start == toks[j - 1].end
                && matches!(toks[j].tok, Tok::Word | Tok::Quoted { .. })
            {
                end = toks[j].end;
                j += 1;
            }
            if j > k + 1 {
                let whole = &s[t.start..end];
                let joined: Vec<u8> =
                    whole.iter().copied().filter(|b| *b != b'"' && *b != b'\'').collect();
                let st = word_style(&joined, Role::Command, t.piped, cat);
                out[t.start..end].fill(st);
                k = j;
                continue;
            }
        }
        out[t.start..t.end].fill(style);
        let expands = match t.tok {
            Tok::Word => true,
            Tok::Quoted { .. } => s[t.start] == b'"',
            _ => false,
        };
        if expands {
            vars(s, t.start, t.end, &mut out);
        }
        k += 1;
    }
    out
}

fn word_style(word: &[u8], role: Role, piped: bool, cat: &dyn Catalog) -> Style {
    match role {
        Role::Command if is_keyword(word) => Style::Keyword,
        Role::Command if word.contains(&b'$') => Style::Plain,
        Role::Command => match cat.resolve(word) {
            Some(Kind::Filter) if !piped => Style::Unknown,
            Some(_) => Style::Command,
            None => Style::Unknown,
        },
        Role::Loop if word == b"in" => Style::Keyword,
        Role::Argument if word.starts_with(b"-") => Style::Flag,
        Role::Argument | Role::Target if cat.exists(word) == Some(true) => Style::Path,
        _ => Style::Plain,
    }
}

/// Mark each `$NAME` and `$?` in `s[from..to]`.
fn vars(s: &[u8], from: usize, to: usize, out: &mut [Style]) {
    let mut i = from;
    while i < to {
        if s[i] == b'$' && i + 1 < to {
            let mut j = i + 1;
            if s[j] == b'?' {
                j += 1;
            } else {
                while j < to && (s[j].is_ascii_alphanumeric() || s[j] == b'_') {
                    j += 1;
                }
            }
            if j > i + 1 {
                out[i..j].fill(Style::Var);
                i = j;
                continue;
            }
        }
        i += 1;
    }
}
