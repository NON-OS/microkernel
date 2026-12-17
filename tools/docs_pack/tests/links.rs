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

//! The links of the shipped pages, which reach source files across the
//! whole checkout; the static-tree check runs it, as the proofs lane
//! holds only docs/ and the two crates.

use std::path::Path;

#[test]
fn every_shipped_link_resolves() {
    let repo = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let built = docs_pack::pack_repo(repo).unwrap();
    for p in &built.problems {
        eprintln!("docs/{}: {:?}: {}", p.page, p.why, p.target);
    }
    assert!(built.problems.is_empty());
    assert!(built.pages > 100);
}
