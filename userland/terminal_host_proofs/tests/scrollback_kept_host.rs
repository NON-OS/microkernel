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

//! What a tab has shown is kept in its memory, a bounded amount of it, and
//! nowhere else: no file of the Terminal that writes to the disk reads the
//! screen or its history, the scrollback and the screen beneath it do no
//! I/O, the bound is set where the tab's screen is made, and the
//! preferences hold none of it. Shift with the page keys reads it back
//! while a program runs. On the whole Terminal the keys and the bound are
//! held in demo_screen_proofs (terminal_scrollback.rs).

use std::path::{Path, PathBuf};

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_terminal/src");
const VT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../nonos_vt/src");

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

/// What reads the text on the screen or in its history.
const READS: [&str; 6] =
    ["scrollback.vt", "text_between", "line_at(", "visible_line", "history_len", "vt.lines"];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("the sources") {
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
fn no_file_that_writes_to_disk_reads_the_screen() {
    let mut all = Vec::new();
    sources(Path::new(SRC), &mut all);
    assert!(all.len() > 500, "only {} sources found", all.len());
    let writers: Vec<&PathBuf> =
        all.iter().filter(|p| WRITES.iter().any(|w| read(p).contains(w))).collect();
    assert!(writers.len() >= 10, "only {} files write", writers.len());
    // The scan finds what it looks for: the copy key reads the screen.
    let copy = read(&Path::new(SRC).join("event/clip.rs"));
    assert!(READS.iter().any(|r| copy.contains(r)), "the reads are named as the sources name them");
    for p in &writers {
        let text = read(p);
        for r in READS {
            assert!(!text.contains(r), "{} writes to disk and reads the screen ({r})", p.display());
        }
    }
}

#[test]
fn the_scrollback_does_no_io() {
    let mut files = Vec::new();
    sources(&Path::new(SRC).join("term/scrollback"), &mut files);
    assert!(files.len() >= 15, "only {} scrollback files", files.len());
    let mut vt = Vec::new();
    sources(Path::new(VT), &mut vt);
    assert!(vt.len() >= 50, "only {} screen files", vt.len());
    for p in files.iter().chain(&vt) {
        let text = read(p);
        for io in ["vfs", "nonos_libc", "ipc", "persist"].iter().chain(&WRITES) {
            assert!(!text.contains(io), "{} names {io}", p.display());
        }
    }
}

#[test]
fn the_history_is_bounded_where_the_screen_is_made() {
    let dims = read(&Path::new(SRC).join("term/dimensions.rs"));
    assert!(dims.contains("pub const SCROLLBACK_ROWS: usize = 3000;"));
    assert!(dims.contains("pub const SCROLLBACK_BYTES: usize = 1536 * 1024;"));
    let made = read(&Path::new(SRC).join("term/scrollback/new.rs"));
    assert!(made.contains("Term::new(COLS, VISIBLE_ROWS, SCROLLBACK_ROWS)"));
    assert!(made.contains("vt.set_history_bytes(SCROLLBACK_BYTES);"), "and in bytes");
    let new = read(&Path::new(VT).join("term/new.rs"));
    assert!(new.contains("scrollback_limit: scrollback.min(MAX_SCROLLBACK),"));
    // Each line is kept, then the oldest go while either bound is passed,
    // the link targets counted with the lines; the newest always stays. The
    // counts are in nonos_vt history_bytes.rs and link_budget.rs.
    let kept = read(&Path::new(VT).join("term/history.rs"));
    let push = kept.find("self.keep(line);").expect("the newest is kept");
    let bound = kept.find("self.bound();").expect("then the bounds");
    assert!(push < bound);
    assert!(kept.contains("while self.scrollback.len() > self.scrollback_limit"));
    assert!(
        kept.contains("|| self.scrollback_bytes + self.link_bytes > self.scrollback_bytes_limit")
    );
    assert!(kept.contains(
        "if self.scrollback.len() <= 1 && self.scrollback.len() <= self.scrollback_limit {"
    ));
    assert!(kept.contains("let Some(gone) = self.scrollback.pop_front() else { return false };"));
    // Each tab makes its own, and the saved preferences hold none of it.
    let state = read(&Path::new(SRC).join("term/state/types.rs"));
    assert!(state.contains("pub scrollback: Scrollback,"));
    let prefs = read(&Path::new(SRC).join("term/prefs/types.rs"));
    let codec = read(&Path::new(SRC).join("term/prefs/codec.rs"));
    assert!(!prefs.contains("scrollback") && !codec.contains("scrollback"));
}

#[test]
fn shift_with_the_page_keys_reads_back_while_a_program_runs() {
    let keys = read(&Path::new(SRC).join("event/fg_keys.rs"));
    let at = keys.find("pub fn fg_key(").expect("the running program's keys");
    let f = &keys[at..at + keys[at..].find("\n}\n").expect("its end")];
    let shift =
        f.find("if m.shift && !m.ctrl && !state.scrollback.vt.alt_active() {").expect("Shift");
    assert!(f.contains("Key::PageUp => state.scrollback.scroll_up(page),"));
    assert!(f.contains("Key::PageDown => state.scrollback.scroll_down(page),"));
    // Taken before the program is sent anything.
    let sent = f.rfind("Some(raw_or_cooked(state, key, m))").expect("then the program");
    assert!(shift < sent);
}
