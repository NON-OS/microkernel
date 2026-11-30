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

//! The line being edited cut into the pieces the shell will read it as, so
//! the colours and the completions follow the shell's own grammar: words,
//! quoted words, the statement separators `;` `&&` `||` `&` and a text line's
//! end, the pipe, and the redirects (a run of digits, `<`, `>` or `>>`, and a
//! `&` joining two streams), exactly as `parse` and `statements` cut them.
//! A quote not yet closed runs to the end of the line.

use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    Word,
    /// A quoted word; `closed` is false while its closing quote is not typed.
    Quoted {
        closed: bool,
    },
    /// `;`, `&&`, `||`, `&`, or a line's end inside the text.
    Sep,
    Pipe,
    Redirect,
}

/// Where a word stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The word that names the command.
    Command,
    /// A word after the command.
    Argument,
    /// The file a redirect reads or writes.
    Target,
    /// The name `for` sets, and its `in`.
    Loop,
    /// Not a word.
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub start: usize,
    pub end: usize,
    pub tok: Tok,
    pub role: Role,
    /// A command word that reads the lines a `|` hands it.
    pub piped: bool,
}

/// The words after which a command starts afresh.
pub fn opens_command(word: &[u8]) -> bool {
    matches!(word, b"if" | b"then" | b"else" | b"do" | b"while")
}

pub fn is_keyword(word: &[u8]) -> bool {
    matches!(word, b"if" | b"then" | b"else" | b"fi" | b"for" | b"in" | b"do" | b"done" | b"while")
}

fn ends_word(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'"' | b'\'' | b'<' | b'>' | b'|' | b';' | b'&')
}

/// The redirect starting at `i`, if one does: where it ends.
fn redirect(s: &[u8], i: usize) -> Option<usize> {
    let mut j = i;
    while j < s.len() && s[j].is_ascii_digit() {
        j += 1;
    }
    let op = *s.get(j)?;
    if !matches!(op, b'<' | b'>') {
        return None;
    }
    let mut end = j + 1;
    if op == b'>' && s.get(end) == Some(&b'>') {
        end += 1;
    }
    if s.get(end) == Some(&b'&') {
        end += 1;
        while end < s.len() && (s[end].is_ascii_digit() || s[end] == b'-') {
            end += 1;
        }
    }
    Some(end)
}

pub fn lex(s: &[u8]) -> Vec<Token> {
    let mut out = Vec::new();
    let mut i = 0;
    // Words left before the next command: 0 at a command's start.
    let mut seen = 0usize;
    let mut after_redirect = false;
    let mut loop_words = 0u8;
    let mut piped = false;
    while i < s.len() {
        let b = s[i];
        if b == b' ' || b == b'\t' {
            i += 1;
            continue;
        }
        let (end, tok) = match b {
            b'\n' | b';' => (i + 1, Tok::Sep),
            b'&' if s.get(i + 1) == Some(&b'&') => (i + 2, Tok::Sep),
            b'|' if s.get(i + 1) == Some(&b'|') => (i + 2, Tok::Sep),
            b'&' => (i + 1, Tok::Sep),
            b'|' => (i + 1, Tok::Pipe),
            b'"' | b'\'' => match s[i + 1..].iter().position(|c| *c == b) {
                Some(n) => (i + n + 2, Tok::Quoted { closed: true }),
                None => (s.len(), Tok::Quoted { closed: false }),
            },
            _ => match redirect(s, i) {
                Some(end) => (end, Tok::Redirect),
                None => {
                    let mut j = i;
                    while j < s.len() && !ends_word(s[j]) {
                        j += 1;
                    }
                    (j.max(i + 1), Tok::Word)
                }
            },
        };
        let role = match tok {
            Tok::Sep | Tok::Pipe => {
                piped = tok == Tok::Pipe;
                seen = 0;
                after_redirect = false;
                loop_words = 0;
                Role::None
            }
            Tok::Redirect => {
                after_redirect = true;
                Role::None
            }
            Tok::Word | Tok::Quoted { .. } => {
                let word = &s[i..end];
                // A word glued to the one before it (`a"b"`) is part of it.
                let glued = out.last().is_some_and(|t: &Token| {
                    t.end == i && matches!(t.tok, Tok::Word | Tok::Quoted { .. })
                });
                if glued {
                    out.last().map_or(Role::Argument, |t: &Token| t.role)
                } else if after_redirect {
                    after_redirect = false;
                    Role::Target
                } else if loop_words > 0 {
                    loop_words -= 1;
                    Role::Loop
                } else if seen == 0 {
                    if tok == Tok::Word && opens_command(word) {
                        Role::Command
                    } else {
                        seen = 1;
                        if tok == Tok::Word && word == b"for" {
                            loop_words = 2;
                        }
                        Role::Command
                    }
                } else {
                    Role::Argument
                }
            }
        };
        let piped = piped && role == Role::Command;
        out.push(Token { start: i, end, tok, role, piped });
        i = end;
    }
    out
}
