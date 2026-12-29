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

//! The states the goldens draw, built the way a refresh would leave them
//! from one fixed tree: the store answers are written into the state here,
//! since no store runs on the host.

use files_screen_proofs::fm::entries::build_entries;
use files_screen_proofs::fm::event_dispatch::on_event;
use files_screen_proofs::fm::listing_state::status_line;
use files_screen_proofs::fm::screen::Screen;
use files_screen_proofs::fm::state::{Mode, PromptKind, State, ViewKind};
use files_screen_proofs::fm::view::rebuild_view;
use nonos_app_skeleton::{InputEvent, InputKind};

/// 24 October 2026 10:00 UTC, the clock of the libc shim, in milliseconds.
const NOW_MS: u64 = 1_792_836_000_000;
const HOUR_MS: u64 = 3_600_000;

/// The tree: each path, its size in bytes, and how long before now it changed.
const TREE: [(&str, u64, u64); 9] = [
    ("/Documents/budget-2026.ods", 48_312, 2),
    ("/Documents/notes.md", 2_150, 5),
    ("/Documents/report-q3.pdf", 1_240_576, 30),
    ("/Documents/Letters/landlord.txt", 1_024, 70),
    ("/Pictures/harbour.png", 3_811_204, 26),
    ("/Pictures/sketch.svg", 18_940, 49),
    ("/Music/field-recording.ogg", 6_220_800, 120),
    ("/Downloads/nonos-0.9.4.iso", 734_003_200, 4),
    ("/readme.txt", 812, 300),
];

fn listed(prefix: &str, view: ViewKind) -> State {
    let mut s = State::new();
    s.owner_pid = 7;
    s.meta_loaded = true;
    s.screen = Screen::Browse;
    s.view = view;
    s.prefix = prefix.into();
    s.listed = prefix.into();
    let paths: Vec<String> = TREE.iter().map(|t| t.0.into()).collect();
    s.all = build_entries(prefix, &paths);
    for e in s.all.iter_mut().filter(|e| !e.is_dir) {
        let t = TREE.iter().find(|t| t.0 == e.full_path).expect("a file of the tree");
        (e.size, e.mtime) = (Some(t.1), NOW_MS - t.2 * HOUR_MS);
    }
    s.usage = Some((TREE.len() as u32, TREE.iter().map(|t| t.1).sum(), 4096));
    rebuild_view(&mut s);
    s.status = b"click or Enter to open";
    s
}

pub fn home() -> State {
    let mut s = listed("/", ViewKind::List);
    s.screen = Screen::Home;
    s.recents = TREE[..5].iter().map(|t| (NOW_MS - t.2 * HOUR_MS, t.0.into())).collect();
    s
}

pub fn documents_list() -> State {
    let mut s = listed("/Documents/", ViewKind::List);
    s.cursor = 1;
    s
}

/// One file kept, one with an older copy kept, one gone at power off and
/// selected, on a start that keeps nothing: the band offers Keep and Remove
/// from disk, and the footer says why keeping is shut.
pub fn kept_and_shut() -> State {
    use nonos_app_skeleton::clients::vfs::KeptAs;
    let mut s = listed("/Documents/", ViewKind::List);
    s.kept.insert("budget-2026.ods".into(), KeptAs::Same);
    s.kept.insert("notes.md".into(), KeptAs::Older);
    s.selected = vec!["/Documents/report-q3.pdf".into()];
    s.status = files_screen_proofs::fm::keep::SHUT;
    s
}

/// The Editor asks Files to keep the file it saved: the footer names it
/// whole and waits for the person's yes or no.
pub fn keep_asked() -> State {
    use nonos_pick_wire::{ask_keep_body, pick_frame, Sender, Store, StoreFailed, ASK_KEEP};
    struct Nothing;
    impl Store for Nothing {
        fn read(&mut self, _: &str, _: u64, _: usize) -> Result<Vec<u8>, StoreFailed> {
            Err(StoreFailed)
        }
        fn exists(&mut self, _: &str) -> bool {
            false
        }
        fn create(&mut self, _: &str) -> Result<(), StoreFailed> {
            Err(StoreFailed)
        }
        fn append(&mut self, _: &str, _: &[u8]) -> Result<(), StoreFailed> {
            Err(StoreFailed)
        }
        fn remove(&mut self, _: &str) {}
        fn finish(&mut self, _: &str, _: &str) -> Result<(), StoreFailed> {
            Err(StoreFailed)
        }
        fn keep(&mut self, _: &str) -> Result<(), u8> {
            Err(nonos_pick_wire::E_IO)
        }
    }
    let mut s = listed("/Documents/", ViewKind::List);
    let editor = Sender { group: 52, in_front: true, name: "app.text_editor" };
    let frame = pick_frame(ASK_KEEP, 0, &ask_keep_body("/Documents/notes.md").unwrap()).unwrap();
    files_screen_proofs::fm::pick::heard(&mut s, &editor, &frame, 0, &mut Nothing);
    s
}

pub fn root_grid() -> State {
    listed("/", ViewKind::Grid)
}

/// The store gave no answer: the pane says so and lists nothing.
pub fn store_silent() -> State {
    let mut s = listed("/", ViewKind::List);
    (s.all, s.entries) = (Vec::new(), Vec::new());
    let silent = nonos_app_skeleton::clients::vfs::TIMEOUT;
    (s.load_error, s.status) = (Some(silent), status_line(silent));
    s
}

/// A new folder being named, reached as a user reaches it: m, then the name.
pub fn new_folder() -> State {
    let mut s = listed("/Documents/", ViewKind::List);
    for ch in "mReceipts".chars() {
        let (flags, x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0, 0);
        let (kind, code) = (InputKind::KeyDown, ch as u32);
        let key = InputEvent { kind, flags, code, x, y, delta_x, delta_y, timestamp_ns };
        on_event(&mut s, key);
    }
    assert!(matches!(s.mode, Mode::Prompt(PromptKind::MkDir)), "m opens the new folder prompt");
    s
}

pub fn help() -> State {
    let mut s = listed("/", ViewKind::List);
    s.mode = Mode::Help;
    s
}
