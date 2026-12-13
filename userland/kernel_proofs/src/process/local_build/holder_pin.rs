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

//! The source pin of the holder token (the hold pin page of the ADR 0006
//! plan). Only the files of `ALLOWED` may name `LocalSignHolder`, none of
//! them may hold `unsafe`, a transmute, a pointer cast or a macro of its own,
//! and each names each constructor a fixed number of times, as a call, a
//! path, a macro argument or a word in a string alike. Every line that
//! hands a holder on is one of `SITES`. Unsafe code could still forge a
//! token from a byte; this pin is the guard against it.

use super::holder_call_tests::NAMES;
use super::holder_sites::{ALLOWED, SITES};

const REFUSED: [&str; 8] =
    ["unsafe", "transmute", "cast::<", ".cast(", "as *const", "as *mut", "ptr::", "macro_rules!"];
const MACROS: [&str; 5] = ["cfg", "env", "format", "matches", "vec"];

fn ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The times `what` is on `line` with no name running on into it.
pub(super) fn bounded(line: &str, what: &str) -> usize {
    let open = what.starts_with(ident);
    let close = what.ends_with(ident);
    let ok = |(i, _): &(usize, &str)| {
        (!open || !line[..*i].ends_with(ident))
            && (!close || !line[i + what.len()..].starts_with(ident))
    };
    line.match_indices(what).filter(ok).count()
}

fn code(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim_start().starts_with("//"))
}

/// The macros `line` invokes, by name.
fn macros(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for (i, _) in line.match_indices('!').filter(|(i, _)| !line[i + 1..].starts_with('=')) {
        let name = line[..i].trim_end_matches(ident);
        let name = &line[name.len()..i];
        if !name.is_empty() {
            out.push(name);
        }
    }
    out
}

/// Whether `line` hands a holder on: a site `SITES` must list.
fn hands(line: &str) -> bool {
    let t = line.trim();
    let rest = t.strip_prefix("holder").map(str::trim_start);
    let field = |r: &str| r.is_empty() || r.starts_with([':', ',', '}']);
    let starts = rest.is_some_and(field) && t != "holder: u32,";
    let words = ["spawn_role", "spawn_next_held", "record_holder", ".holder", ".sign_holder"];
    starts
        || words.iter().any(|w| bounded(line, w) > 0)
        || ["holder: Some(", "HeldSign"].iter().any(|w| line.contains(w))
        || (line.contains("Start {") && bounded(line, "holder") > 0)
}

/// What the kernel sources `srcs`, by file under src/, do against the pin.
pub(super) fn problems(srcs: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    for (file, text) in srcs {
        let allowed = ALLOWED.iter().find(|(f, _)| f == file);
        let names = text.contains("LocalSignHolder");
        match (names, allowed) {
            (true, None) => out.push(format!("{file} names LocalSignHolder")),
            (false, Some(_)) => out.push(format!("{file} no longer names LocalSignHolder")),
            _ => {}
        }
        let Some((_, want)) = allowed else { continue };
        for line in code(text) {
            for r in REFUSED.iter().filter(|r| line.contains(*r)) {
                out.push(format!("{file} holds {r}: {line}"));
            }
            for m in macros(line).into_iter().filter(|m| !MACROS.contains(m)) {
                out.push(format!("{file} invokes {m}!: {line}"));
            }
        }
        for (n, want) in NAMES.iter().zip(want) {
            let got: usize = code(text).map(|l| bounded(l, n)).sum();
            if got != *want {
                out.push(format!("{file} names {n} {got} times, not {want}"));
            }
        }
    }
    let mut found: Vec<(&str, &str)> = srcs
        .iter()
        .flat_map(|(f, t)| code(t).filter(|l| hands(l)).map(move |l| (f.as_str(), l.trim())))
        .collect();
    for site in SITES {
        match found.iter().position(|s| *s == site) {
            Some(i) => drop(found.swap_remove(i)),
            None => out.push(format!("a site is gone: {site:?}")),
        }
    }
    out.extend(found.iter().map(|s| format!("a holder handed on at {s:?}")));
    out
}
