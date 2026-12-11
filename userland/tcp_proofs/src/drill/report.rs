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
//! A tree of scripts run one by one: a line each, PASS, PASS-FIELDS (TCP
//! fields matched, the window of the stack or options differ), FAIL or N/A
//! with its reason, then the counts. N/A is never counted as a pass.

use std::path::{Path, PathBuf};
use std::string::String;
use std::vec::Vec;

use super::run::{run, Verdict};

#[derive(Default, Debug, PartialEq)]
pub struct Counts {
    pub pass: usize,
    pub core: usize,
    pub fail: usize,
    pub na: usize,
}

fn scripts(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            scripts(&p, out);
        } else if p.extension().is_some_and(|e| e == "pkt") {
            out.push(p);
        }
    }
}

/// Run every script under `dir`; the report text and its counts.
pub fn suite(dir: &Path) -> (String, Counts) {
    let mut paths = Vec::new();
    scripts(dir, &mut paths);
    let (mut text, mut c) = (String::new(), Counts::default());
    for p in paths {
        let name = p.strip_prefix(dir).unwrap_or(&p).display().to_string();
        let body = std::fs::read_to_string(&p).unwrap_or_default();
        let verdict = std::panic::catch_unwind(|| run(&body))
            .unwrap_or_else(|_| Verdict::Fail("the run panicked".into()));
        let line = match verdict {
            Verdict::Pass => {
                c.pass += 1;
                format!("PASS {name}")
            }
            Verdict::PassCore(d) => {
                c.core += 1;
                format!("PASS-FIELDS {name}: {}", d.join("; "))
            }
            Verdict::Fail(e) => {
                c.fail += 1;
                format!("FAIL {name}: {e}")
            }
            Verdict::NotApplicable(e) => {
                c.na += 1;
                format!("N/A {name}: {e}")
            }
        };
        text.push_str(&line);
        text.push('\n');
    }
    text.push_str(&format!(
        "total: {} pass, {} pass on TCP's fields with the stack's own window or options, {} fail, {} not applicable\n",
        c.pass, c.core, c.fail, c.na
    ));
    (text, c)
}
