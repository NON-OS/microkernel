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

//! `docs_pack`: build the Docs app pack and report what it holds.
//!
//! ```text
//! docs_pack [--repo DIR] [--out FILE] [--strict] [--problems] [--query WORDS]
//! ```
//!
//! `--strict` fails on an unresolved link; `--problems` lists each one;
//! `--query` runs a search on the built pack and prints the time it took.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use nonos_docs_core::pack::Pack;

fn main() -> ExitCode {
    let mut repo = PathBuf::from(".");
    let (mut out, mut strict, mut list, mut query) = (None, false, false, None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--repo" => repo = args.next().map(PathBuf::from).unwrap_or(repo),
            "--out" => out = args.next().map(PathBuf::from),
            "--strict" => strict = true,
            "--problems" => list = true,
            "--query" => query = args.next(),
            _ => {
                eprintln!("docs_pack: unknown argument `{a}`");
                return ExitCode::from(2);
            }
        }
    }
    let built = match docs_pack::pack_repo(&repo) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("docs_pack: {e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(pack) = Pack::open(&built.bytes) else {
        eprintln!("docs_pack: the built pack does not read back");
        return ExitCode::FAILURE;
    };
    println!(
        "docs_pack: {} sections, {} pages shipped, {} left out, {} words, {} bytes, {} unresolved links",
        built.sections,
        built.pages,
        built.left_out,
        pack.word_count(),
        built.bytes.len(),
        built.problems.len()
    );
    if list {
        for p in &built.problems {
            println!("docs/{}: {:?}: {}", p.page, p.why, p.target);
        }
    }
    if let Some(q) = query {
        let t = Instant::now();
        let found = pack.search(&q, 10);
        let us = t.elapsed().as_micros();
        for f in &found {
            println!("{:>6}  {}  ({})", f.score, pack.pages[f.page].path, pack.pages[f.page].title);
        }
        println!("docs_pack: `{q}`: {} results in {us} us", found.len());
    }
    if let Some(path) = out {
        if let Err(e) = std::fs::write(&path, &built.bytes) {
            eprintln!("docs_pack: {}: {e}", path.display());
            return ExitCode::FAILURE;
        }
    }
    if strict && !built.problems.is_empty() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
