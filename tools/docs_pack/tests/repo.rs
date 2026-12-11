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

//! The pack of this checkout, and the manifest reader.

use std::path::Path;
use std::time::Instant;

use docs_pack::manifest;
use nonos_docs_core::pack::Pack;

fn repo() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

#[test]
fn every_shipped_link_resolves() {
    let built = docs_pack::pack_repo(repo()).unwrap();
    for p in &built.problems {
        eprintln!("docs/{}: {:?}: {}", p.page, p.why, p.target);
    }
    assert!(built.problems.is_empty());
    assert!(built.pages > 100);
}

#[test]
fn nav_places_every_page_in_one_task() {
    let built = docs_pack::pack_repo(repo()).unwrap();
    let ids: Vec<&str> = built.tasks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, docs_pack::nav::TASKS);
    let mut all: Vec<&String> = built.tasks.iter().flat_map(|t| &t.pages).collect();
    let n = all.len();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), n);
}

#[test]
fn search_answers_in_under_five_milliseconds() {
    let built = docs_pack::pack_repo(repo()).unwrap();
    let pack = Pack::open(&built.bytes).unwrap();
    for q in ["terminal", "install", "nsh", "verify release", "py", "capability token", "air"] {
        let t = Instant::now();
        let found = pack.search(q, 20);
        let took = t.elapsed();
        assert!(!found.is_empty(), "{q}");
        assert!(took.as_micros() < 5_000, "{q}: {took:?}");
    }
}

#[test]
fn every_page_decodes() {
    let built = docs_pack::pack_repo(repo()).unwrap();
    let pack = Pack::open(&built.bytes).unwrap();
    for i in 0..pack.pages.len() {
        assert!(pack.blocks(i).is_some(), "{}", pack.pages[i].path);
    }
}

#[test]
fn manifest_reader() {
    let ok = "[[section]]\ndir = \"using\"\ntitle = \"Using\"\nship = true\nreason = \"r\"\nskip = [\"a\", \"b\"]\n";
    let s = manifest::read(ok).unwrap();
    assert_eq!(s[0].skip, ["a", "b"]);
    assert!(s[0].ship);
    assert!(manifest::read("[[section]]\ndir = \"x\"\ntitel = \"t\"\n").is_err());
    assert!(manifest::read("[[section]]\ndir = \"x\"\n").is_err());
    assert!(manifest::read(
        "[[section]]\ndir = \"x\"\ntitle = \"t\"\nreason = \"r\"\nship = yes\n"
    )
    .is_err());
}
