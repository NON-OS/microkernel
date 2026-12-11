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

//! `forge bench-check <benchmark> <scratch>`: that a benchmark is fair.

use std::path::{Path, PathBuf};

use crate::bench::{projects, verify};

/// The tests of every project pass on its
/// reference (`<benchmark>/reference/<project>`) and fail without it.
pub fn bench_check(suite: &Path, scratch: &Path, tools: &[PathBuf]) -> Result<String, String> {
    let mut out = String::new();
    let mut bad = 0;
    for p in projects(suite)? {
        let (with, without) =
            verify(&p, &suite.join("reference").join(&p.name), &scratch.join(&p.name), tools)?;
        if !(with && without) {
            bad += 1;
        }
        out.push_str(&format!("{:<24} reference {} bare {}\n", p.name, pass(with), pass(!without)));
    }
    match bad {
        0 => Ok(out),
        n => Err(format!("{out}{n} projects are not fair")),
    }
}

fn pass(ok: bool) -> &'static str {
    if ok {
        "passes"
    } else {
        "fails"
    }
}
