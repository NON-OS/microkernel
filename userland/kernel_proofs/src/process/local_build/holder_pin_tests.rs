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

//! The source pin of the holder token (holder_pin.rs) holds of the kernel
//! sources, and each forgery the review of unit 4a planted, planted here in
//! a copy of them, is refused.

use super::holder_pin::problems;
use super::holder_plants::PLANTS;

/// Every kernel source under src/, by file.
pub(super) fn sources() -> Vec<(String, String)> {
    use std::fs;
    use std::path::Path;
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        for e in fs::read_dir(dir).expect("src/ reads") {
            let p = e.expect("an entry").path();
            if p.is_dir() {
                walk(root, &p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let name = p.strip_prefix(root).expect("under src").to_string_lossy().into();
                out.push((name, fs::read_to_string(&p).expect("a source reads")));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out
}

/// The sources with `text` put in `file`: in place of `old`, or after it
/// all when `old` is empty, or as a new file.
fn planted(file: &str, old: &str, text: &str) -> Vec<(String, String)> {
    let mut srcs = sources();
    match srcs.iter_mut().find(|(f, _)| f == file) {
        Some((_, t)) if old.is_empty() => t.push_str(text),
        Some((_, t)) => {
            assert!(t.contains(old), "{file}: no {old}");
            *t = t.replacen(old, text, 1);
        }
        None => srcs.push((file.into(), text.into())),
    }
    srcs
}

#[test]
fn the_kernel_sources_hold_to_the_pin() {
    let found = problems(&sources());
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn each_planted_forgery_is_refused() {
    for (what, file, old, text) in PLANTS {
        assert!(!problems(&planted(file, old, text)).is_empty(), "{what} is not refused");
    }
}
