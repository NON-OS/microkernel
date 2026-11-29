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

//! Tab completion: what word the cursor ends, what it can become, and the
//! text that replaces it.
//!
//! The word's place in the command decides what is offered, by the same
//! reading the shell gives the line (`lex`): a command's name is completed
//! from the catalog's commands, `$NAME` from the variables, a redirect's
//! target from the files, and any other word from what the catalog says the
//! command takes, then from the files.

use super::catalog::{best, fit, Catalog, Entry, Fit, Kind};
use super::lex::{lex, Role, Tok};
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Command,
    Var,
    Argument,
    Path,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ctx {
    /// Where the word starts; completion replaces `start..cursor`.
    pub start: usize,
    pub cursor: usize,
    /// The word as typed, without its opening quote or `$`.
    pub typed: Vec<u8>,
    /// The quote the word opened, if it opened one.
    pub quote: Option<u8>,
    pub what: What,
    /// The command the word belongs to, for an argument.
    pub command: Vec<u8>,
    /// The word names a command that reads a pipe.
    pub piped: bool,
}

/// The word the cursor ends, and what it can be.
pub fn context(s: &[u8], cursor: usize) -> Ctx {
    let head = &s[..cursor.min(s.len())];
    let toks = lex(head);
    let word = toks
        .last()
        .filter(|t| t.end == head.len() && matches!(t.tok, Tok::Word | Tok::Quoted { .. }));
    let (start, role, piped) = match word {
        Some(t) => (t.start, t.role, t.piped),
        None => {
            // An empty word at the cursor stands where a word typed there would.
            let mut probe = head.to_vec();
            if !probe.last().is_none_or(|b| {
                matches!(b, b' ' | b'\t' | b'\n' | b';' | b'|' | b'&' | b'<' | b'>')
            }) {
                probe.push(b' ');
            }
            probe.push(b'x');
            let last = lex(&probe).last().copied();
            (head.len(), last.map_or(Role::Command, |t| t.role), last.is_some_and(|t| t.piped))
        }
    };
    let raw = &head[start..];
    let (quote, typed) = match raw.first() {
        Some(q @ (b'"' | b'\''))
            if word.is_some_and(|t| matches!(t.tok, Tok::Quoted { closed: false })) =>
        {
            (Some(*q), raw[1..].to_vec())
        }
        _ => (None, raw.to_vec()),
    };
    let (what, typed) = if typed.starts_with(b"$") && quote != Some(b'\'') {
        (What::Var, typed[1..].to_vec())
    } else {
        let what = match role {
            Role::Command => What::Command,
            Role::Target => What::Path,
            _ => What::Argument,
        };
        (what, typed)
    };
    let command = toks
        .iter()
        .rev()
        .take_while(|t| !matches!(t.tok, Tok::Sep | Tok::Pipe))
        .filter(|t| t.role == Role::Command && t.tok == Tok::Word)
        .last()
        .map(|t| head[t.start..t.end].to_vec())
        .unwrap_or_default();
    Ctx { start, cursor: head.len(), typed, quote, what, command, piped }
}

/// What the word can become, best fits only, sorted.
pub fn candidates(ctx: &Ctx, cat: &dyn Catalog) -> Vec<Entry> {
    let mut all = Vec::new();
    match ctx.what {
        What::Command => {
            cat.commands(&mut all);
            all.retain(|e| (e.kind == Kind::Filter) == ctx.piped);
            if ctx.typed.contains(&b'/') {
                paths(&ctx.typed, cat, &mut all);
            }
        }
        What::Var => {
            let mut names = Vec::new();
            cat.vars(&mut names);
            all.extend(names.iter().map(|n| Entry::new(n, Kind::Var, b"")));
        }
        What::Path => paths(&ctx.typed, cat, &mut all),
        What::Argument => {
            cat.arguments(&ctx.command, &mut all);
            if !ctx.typed.starts_with(b"-") {
                paths(&ctx.typed, cat, &mut all);
            }
        }
    }
    best(all, &ctx.typed)
}

/// The files that could complete `typed`: the entries of the directory it
/// names up to its last `/`, under that directory's name. A name starting
/// with `.` is offered only when `.` is typed.
fn paths(typed: &[u8], cat: &dyn Catalog, out: &mut Vec<Entry>) {
    let cut = typed.iter().rposition(|b| *b == b'/').map_or(0, |i| i + 1);
    let (dir, base) = typed.split_at(cut);
    let mut listed = Vec::new();
    let asked = match dir {
        b"" => b"" as &[u8],
        b"/" => b"/",
        d => &d[..d.len() - 1],
    };
    if !cat.list_dir(asked, &mut listed) {
        return;
    }
    for (name, is_dir) in listed {
        if name.starts_with(b".") && !base.starts_with(b".") {
            continue;
        }
        let mut full = dir.to_vec();
        full.extend_from_slice(&name);
        if is_dir {
            full.push(b'/');
        }
        out.push(Entry {
            name: full,
            kind: if is_dir { Kind::Dir } else { Kind::File },
            about: Vec::new(),
        });
    }
}

/// The longest start every candidate shares, when it extends what was
/// typed; only candidates that start with the typed word exactly count.
pub fn common_start(ctx: &Ctx, cands: &[Entry]) -> Option<Vec<u8>> {
    let first = cands.first()?;
    if cands.iter().any(|c| fit(&c.name, &ctx.typed) != Some(Fit::Prefix)) {
        return None;
    }
    let mut n = first.name.len();
    for c in &cands[1..] {
        n = n.min(first.name.iter().zip(&c.name).take_while(|(a, b)| a == b).count());
    }
    while n > 0 && core::str::from_utf8(&first.name[..n]).is_err() {
        n -= 1;
    }
    (n > ctx.typed.len()).then(|| first.name[..n].to_vec())
}

/// Bytes the shell reads as something other than text outside quotes.
fn special(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b';' | b'&' | b'|' | b'<' | b'>' | b'"' | b'\'' | b'$')
}

/// The text that replaces `ctx.start..ctx.cursor` for `name`. `whole` adds
/// what ends the word: the closing quote and a space, unless it is a
/// directory, which the next Tab goes into.
pub fn replacement(ctx: &Ctx, name: &[u8], kind: Kind, whole: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let dir = kind == Kind::Dir;
    if ctx.what == What::Var {
        if let Some(q) = ctx.quote {
            out.push(q);
        }
        out.push(b'$');
        out.extend_from_slice(name);
    } else {
        let quote = ctx.quote.or_else(|| {
            name.iter()
                .any(|b| special(*b))
                .then(|| if name.contains(&b'\'') { b'"' } else { b'\'' })
        });
        if let Some(q) = quote {
            out.push(q);
            out.extend_from_slice(name);
            if whole && !dir {
                out.push(q);
            }
        } else {
            out.extend_from_slice(name);
        }
    }
    if whole && !dir {
        if let (What::Var, Some(q)) = (ctx.what, ctx.quote) {
            out.push(q);
        }
        out.push(b' ');
    }
    out
}
