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

//! The constructors of `LocalSignHolder` are found by their own names, not
//! by the path to them, so an alias of the type, an `impl` of it elsewhere
//! or a function pointer to a constructor is still seen as a call site.

use super::lines_with;

pub(super) const NAMES: [&str; 3] = ["linux_install", "terminal", "spawn_proof"];

fn ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A constructor named on `line` as a call, `name(`, or as a path end,
/// `::name` not followed by `::`. A `use` line cannot import one.
fn names_one(line: &str) -> bool {
    let code = line.trim_start();
    if code.starts_with("//") || code.starts_with("use ") || code.starts_with("pub use ") {
        return false;
    }
    NAMES.iter().any(|n| {
        line.match_indices(n).any(|(i, _)| {
            let before = &line[..i];
            let after = &line[i + n.len()..];
            let bounded = !before.ends_with(ident) && !after.starts_with(ident);
            let called = after.trim_start().starts_with('(') && !before.ends_with("fn ");
            let path = before.ends_with("::") && !after.starts_with("::");
            bounded && (called || path)
        })
    })
}

/// Every line under src/ that names a constructor of `LocalSignHolder` by
/// its own name, or the type with `::`, by file.
pub(super) fn made() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = NAMES
        .iter()
        .flat_map(|n| lines_with(n))
        .chain(lines_with("LocalSignHolder::"))
        .filter(|(_, l)| names_one(l) || is_path(l))
        .collect();
    out.sort();
    out.dedup();
    out
}

fn is_path(line: &str) -> bool {
    let code = line.trim_start();
    line.contains("LocalSignHolder::") && !code.starts_with("//") && !code.starts_with("use ")
}

/// Whether `code` is a `type` item, at any visibility.
fn type_item(code: &str) -> bool {
    let mut c = code.trim_start();
    if let Some(rest) = c.strip_prefix("pub") {
        c = rest.trim_start();
        if c.starts_with('(') {
            c = c.split_once(')').map_or("", |(_, r)| r).trim_start();
        }
    }
    c.starts_with("type ")
}

fn renamed(line: &str) -> bool {
    let code = line.trim_start();
    !code.starts_with("//") && (line.contains(" as ") || type_item(code) || line.contains("impl "))
}

#[test]
fn the_token_and_its_kind_are_named_by_their_own_names_alone() {
    for what in ["sign_holder::*", "sign_holder::{", "pcb_hold::*", "pcb_hold::{"] {
        let hits = lines_with(what);
        assert!(hits.is_empty(), "{what}: {hits:?}");
    }
    for (name, home) in [("LocalSignHolder", "userspace/sign_holder.rs"), ("HeldSign", "")] {
        let hits: Vec<_> =
            lines_with(name).into_iter().filter(|(f, l)| f != home && renamed(l)).collect();
        assert!(hits.is_empty(), "an alias or an impl of {name}: {hits:?}");
    }
}

#[test]
fn a_type_item_is_seen_at_any_visibility() {
    for item in ["type T = X;", "pub type T = X;", "pub(crate) type T = X;", "pub(super) type T"] {
        assert!(renamed(item), "{item}");
    }
    assert!(renamed("    pub(in crate::userspace) type Tok = LocalSignHolder;"));
    assert!(!renamed("    let typed = LocalSignHolder::terminal();"));
}

#[test]
fn an_alias_or_a_pointer_is_still_a_call_site() {
    assert!(names_one("    let start = Start { tool, holder: Some(H::terminal()) };"));
    assert!(names_one("    let f = H::spawn_proof;"));
    assert!(names_one("        Self::linux_install ()"));
    assert!(!names_one("use crate::arch::aarch64::exceptions::terminal;"));
    assert!(!names_one("    pub(in crate::userspace) fn terminal() -> Self {"));
    assert!(!names_one("    capsule_linux::terminal::run(argv)"));
    assert!(!names_one("    let terminal_count = spawn_proof_pid();"));
}
