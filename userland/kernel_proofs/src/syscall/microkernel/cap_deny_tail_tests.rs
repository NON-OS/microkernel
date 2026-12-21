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

//! Every `[CAP-DENY]` line of the kernel is written to the serial console,
//! whose tail MkLogTail hands to the Terminal's `log`, through the one
//! budgeted helper that cleans it (sys::serial::cap_deny): none goes through
//! a log macro, whose lines stay in the RAM log no caller reads, and none
//! through a bare println. Every file under src/ is read as it stands.

use std::fs;
use std::path::{Path, PathBuf};

const MACROS: [&str; 4] = ["warn!(", "info!(", "debug!(", "error!("];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("src/ reads") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The statement a `[CAP-DENY]` at `at` stands in: back to the last `;`,
/// `{` or `}` before it.
fn statement(text: &str, at: usize) -> &str {
    let start = text[..at].rfind([';', '{', '}']).map_or(0, |i| i + 1);
    &text[start..at]
}

#[test]
fn every_cap_deny_line_reaches_the_console_tail() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    assert!(files.len() > 500, "the whole kernel tree is read: {}", files.len());
    let mut seen = 0;
    for f in files {
        let text = fs::read_to_string(&f).expect("a source reads");
        for (at, _) in text.match_indices("\"[CAP-DENY]") {
            seen += 1;
            let head = statement(&text, at);
            for m in MACROS {
                assert!(!head.contains(m), "{} logs a [CAP-DENY] line by {m}", f.display());
            }
        }
    }
    assert!(seen >= 10, "the refusal lines are found: {seen}");
}

/// Where `what` first stands near `at`: from 40 bytes before it, as in
/// `cap_deny("[CAP-DENY] ...")`, to 400 after.
fn follows(text: &str, at: usize, what: &str) -> Option<usize> {
    let mut from = at.saturating_sub(40);
    while !text.is_char_boundary(from) {
        from -= 1;
    }
    text[from..].find(what).filter(|&i| i < 440)
}

#[test]
fn every_cap_deny_line_goes_through_the_budgeted_helper() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    let mut sites = 0;
    for f in files.iter().filter(|f| !f.ends_with("tool_why.rs") && !f.ends_with("cap_deny.rs")) {
        let text = fs::read_to_string(f).expect("a source reads");
        for (at, _) in text.match_indices("\"[CAP-DENY]") {
            let helper = follows(&text, at, "cap_deny(");
            assert!(helper.is_some(), "{} writes a [CAP-DENY] line elsewhere", f.display());
            let bare = follows(&text, at, "println(");
            assert!(bare.is_none_or(|b| b > helper.unwrap()), "{} prints one bare", f.display());
            sites += 1;
        }
        assert!(!text.contains("println(why.line("), "{} prints a tool refusal bare", f.display());
    }
    assert!(sites >= 25, "the refusal sites are found: {sites}");
}
