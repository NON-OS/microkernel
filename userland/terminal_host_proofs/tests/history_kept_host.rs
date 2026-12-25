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

//! The commands a tab has run are kept in its memory and nowhere else: no
//! file of the Terminal that writes, keeps, copies or moves a file reads the
//! history, the history itself does no I/O, and the preferences the
//! Terminal saves hold none of it. A person can still write the list out on
//! purpose (`history > file`), as with any command's output.

use std::path::{Path, PathBuf};

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_terminal/src");

/// What a file calls to put bytes on the disk or move them there.
const WRITES: [&str; 9] = [
    "vfs::write_file",
    "vfs::persist",
    "write_file(",
    "VfsWriter",
    "open_write",
    "vfs::copy",
    "vfs::rename",
    "vfs::keep",
    "journal_touch",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("the terminal's sources") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("a source file")
}

#[test]
fn no_file_that_writes_to_disk_reads_the_history() {
    let mut all = Vec::new();
    sources(Path::new(SRC), &mut all);
    assert!(all.len() > 500, "only {} sources found", all.len());
    let writers: Vec<&PathBuf> =
        all.iter().filter(|p| WRITES.iter().any(|w| read(p).contains(w))).collect();
    assert!(writers.len() >= 10, "only {} files write", writers.len());
    assert!(
        writers.iter().any(|p| p.ends_with("term/prefs/store.rs")),
        "the preferences are saved"
    );
    for p in &writers {
        let text = read(p);
        assert!(!text.contains("history"), "{} writes to disk and names the history", p.display());
    }
}

#[test]
fn the_history_does_no_io() {
    let mut files = Vec::new();
    sources(&Path::new(SRC).join("term/history"), &mut files);
    assert!(files.len() >= 10, "only {} history files", files.len());
    for name in ["event/on_up.rs", "event/on_down.rs"] {
        files.push(Path::new(SRC).join(name));
    }
    for p in &files {
        let text = read(p);
        for io in ["vfs", "nonos_libc", "ipc", "write_file", "persist"] {
            assert!(!text.contains(io), "{} names {io}", p.display());
        }
    }
    // Fixed arrays in the tab's state, no allocation behind them to spill.
    let types = read(&Path::new(SRC).join("term/history/types.rs"));
    assert!(types.contains("pub(super) entries: [[u8; LINE_MAX]; HISTORY_DEPTH],"));
    let state = read(&Path::new(SRC).join("term/state/types.rs"));
    assert!(state.contains("pub history: History,"), "each tab holds its own");
}

#[test]
fn the_saved_preferences_hold_no_history() {
    let types = read(&Path::new(SRC).join("term/prefs/types.rs"));
    let at = types.find("pub struct Prefs {").expect("the record");
    let body = &types[at..at + types[at..].find("\n}").expect("its end")];
    let fields: Vec<&str> = body
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub ")?.split(':').next())
        .filter(|f| !f.starts_with("struct"))
        .collect();
    assert_eq!(
        fields,
        ["theme", "font_scale", "cursor", "rails", "world", "projects", "project_count"]
    );
    let codec = read(&Path::new(SRC).join("term/prefs/codec.rs"));
    assert!(!codec.contains("history") && !types.contains("history"));
}
