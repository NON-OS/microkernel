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

//! A Python class that sets an attribute of the same name as one of its
//! methods: `self.sections = []` beside `def sections(self)`. The instance
//! attribute hides the method, and the test `cfg.sections()` fails with
//! "'list' object is not callable", an error that points at the test, not
//! at the line that caused it. bench8 12-bank-account and 34-iniconf both
//! ended this way. The files of the coder are read as text, never run.

mod once;
mod twice;

pub use once::once;
pub use twice::twice;

use crate::tree::Change;

/// Each hidden method in the written Python files, as a sentence for the
/// next attempt; nothing when there is none.
pub fn shadows(changes: &[Change]) -> String {
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (class, name) in hidden(&text) {
            out.push_str(&format!(
                "\nIn {}, class {class} sets self.{name}, which hides its method {name}(): \
                 calling {name}() then fails. Give the attribute another name.\n",
                c.path
            ));
        }
    }
    out
}

/// (class, name) for each top-level class that both defines a method `name`
/// and assigns `self.name`.
fn hidden(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut class: Option<(String, Vec<String>, Vec<String>)> = None;
    let close = |c: Option<(String, Vec<String>, Vec<String>)>, found: &mut Vec<_>| {
        if let Some((name, methods, attrs)) = c {
            let mut hit: Vec<&String> = attrs.iter().filter(|a| methods.contains(a)).collect();
            hit.dedup();
            hit.into_iter().for_each(|a| found.push((name.clone(), a.clone())));
        }
    };
    for line in text.lines() {
        let top = !line.starts_with([' ', '\t']) && !line.trim().is_empty();
        if top && !line.starts_with('#') && !line.starts_with('@') {
            close(class.take(), &mut found);
            if let Some(rest) = line.strip_prefix("class ") {
                let name: String =
                    rest.chars().take_while(|ch| ch.is_alphanumeric() || *ch == '_').collect();
                class = Some((name, Vec::new(), Vec::new()));
            }
            continue;
        }
        let Some((_, methods, attrs)) = class.as_mut() else { continue };
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("def ") {
            methods.push(ident(rest));
        }
        let mut at = t;
        while let Some(i) = at.find("self.") {
            let rest = &at[i + 5..];
            let name = ident(rest);
            let after = rest[name.len()..].trim_start();
            if !name.is_empty() && after.starts_with('=') && !after.starts_with("==") {
                attrs.push(name);
            }
            at = rest;
        }
    }
    close(class.take(), &mut found);
    found
}

fn ident(s: &str) -> String {
    s.chars().take_while(|ch| ch.is_alphanumeric() || *ch == '_').collect()
}
