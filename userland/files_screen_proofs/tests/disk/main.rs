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

//! Files on a disk that is full and on one served read only: every write
//! path says which in plain words, leaves no half-made file, and keeps
//! what was there.

mod fake;
mod keep;

use fake::FakeDisk;
use files_screen_proofs::fm::clipboard::Clip;
use files_screen_proofs::fm::clipboard_paste::paste_on;
use files_screen_proofs::fm::duplicate::duplicate_on;
use files_screen_proofs::fm::entries::Entry;
use files_screen_proofs::fm::event_undo::undo_on;
use files_screen_proofs::fm::full_words::{
    Refusals, CAN_ONLY_READ, FULL, GONE, SOME_CAN_ONLY_READ, SOME_FULL, SOME_GONE,
};
use files_screen_proofs::fm::perms::toggle_on;
use files_screen_proofs::fm::prompt_commit::commit_on;
use files_screen_proofs::fm::state::{PromptKind, State};
use files_screen_proofs::fm::store_meta::save_on;
use files_screen_proofs::fm::undo::Op;
use nonos_app_skeleton::clients::vfs::{errmsg, NO_SPACE, READ_ONLY};

fn entry(path: &str, is_dir: bool) -> Entry {
    let label = path.trim_end_matches('/').rsplit('/').next().unwrap().into();
    Entry { label, full_path: path.into(), is_dir, size: None, mtime: 0, writable: true }
}

/// Files showing `prefix`, its cursor on the first of `rows`.
fn showing(prefix: &str, rows: &[(&str, bool)]) -> State {
    let mut s = State::new();
    s.prefix = prefix.into();
    s.entries = rows.iter().map(|&(p, d)| entry(p, d)).collect();
    s.all = s.entries.clone();
    s
}

fn clip(path: &str) -> Clip {
    Clip { path: path.into(), is_dir: false, cut: false }
}

#[test]
fn the_vfs_words_for_full_and_read_only_are_said_plainly() {
    assert_eq!(errmsg(-28), NO_SPACE);
    assert_eq!(errmsg(-30), READ_ONLY);
    assert!(FULL.starts_with(b"No room left where it goes"));
    assert_eq!(CAN_ONLY_READ, b"This disk can only be read");
    let mut met = Refusals::default();
    assert!(met.note(Ok(())));
    assert!(!met.note(Err(READ_ONLY)));
    assert_eq!(met.words(b"done", b"some", b"none"), SOME_CAN_ONLY_READ);
    assert!(!met.note(Err(NO_SPACE)));
    assert_eq!(met.words(b"done", b"some", b"none"), SOME_FULL, "full is said first");
    let mut other = Refusals::default();
    other.note(Err("not found"));
    assert_eq!(other.words(b"done", b"some", b"none"), b"none");
    assert_eq!(other.why("delete failed"), "delete failed");
}

#[test]
fn a_new_file_on_a_full_disk_says_so_and_makes_nothing() {
    let mut disk = FakeDisk::new(0).folder("/docs");
    let mut s = showing("/docs/", &[]);
    assert_eq!(commit_on(&mut disk, &mut s, PromptKind::NewFile, "notes.txt"), FULL);
    assert!(!disk.has("/docs/notes.txt"));
    assert!(s.undo.is_empty(), "nothing made, nothing to undo");
}

#[test]
fn a_new_file_or_folder_on_a_read_only_disk_says_it_can_only_be_read() {
    let mut disk = FakeDisk::new(64).folder("/toolchains").serving_read_only("/toolchains");
    let mut s = showing("/toolchains/", &[]);
    for kind in [PromptKind::NewFile, PromptKind::MkDir] {
        assert_eq!(commit_on(&mut disk, &mut s, kind, "x"), CAN_ONLY_READ);
    }
    assert!(!disk.has("/toolchains/x"));
    assert_eq!(disk.room, 64);
}

#[test]
fn a_new_file_named_as_one_there_keeps_that_file_whole() {
    let mut disk = FakeDisk::new(64).with("/docs/plan.txt", b"the plan");
    let mut s = showing("/docs/", &[("/docs/plan.txt", false)]);
    assert_eq!(commit_on(&mut disk, &mut s, PromptKind::NewFile, "plan.txt"), b"already exists");
    assert_eq!(disk.bytes("/docs/plan.txt"), Some(&b"the plan"[..]));
    assert!(s.undo.is_empty(), "an undo would have removed the file that was there");
}

#[test]
fn a_new_folder_on_a_full_disk_says_so() {
    let mut disk = FakeDisk::new(0);
    let mut s = showing("/", &[]);
    assert_eq!(commit_on(&mut disk, &mut s, PromptKind::MkDir, "music"), FULL);
    assert!(!disk.has("/music"));
}

#[test]
fn a_rename_on_a_read_only_disk_keeps_the_name() {
    let mut disk = FakeDisk::new(8).with("/pkg/a.bin", b"a").serving_read_only("/pkg");
    let mut s = showing("/pkg/", &[("/pkg/a.bin", false)]);
    assert_eq!(commit_on(&mut disk, &mut s, PromptKind::Rename, "b.bin"), CAN_ONLY_READ);
    assert!(disk.has("/pkg/a.bin") && !disk.has("/pkg/b.bin"));
}

#[test]
fn a_delete_on_a_read_only_disk_keeps_every_file_and_the_undo() {
    let mut disk = FakeDisk::new(8).with("/pkg/a.bin", b"a").serving_read_only("/pkg");
    let mut s = showing("/pkg/", &[("/pkg/a.bin", false)]);
    s.undo.push(Op::Unlink { path: "/docs/kept".into() });
    assert_eq!(commit_on(&mut disk, &mut s, PromptKind::Delete, "y"), CAN_ONLY_READ);
    assert!(disk.has("/pkg/a.bin"));
    assert!(!s.undo.is_empty(), "nothing was deleted, so the undo stack stays");
}

#[test]
fn a_paste_on_a_full_disk_keeps_what_fitted_and_none_half_made() {
    // Room for the first copy (5 bytes and its entry) and not the second.
    let mut disk = FakeDisk::new(6).with("/a/one", b"11111").with("/a/two", b"22222");
    let mut s = showing("/b/", &[]);
    s.clipboard = vec![clip("/a/one"), clip("/a/two")];
    assert_eq!(paste_on(&mut disk, &mut s), SOME_FULL);
    assert_eq!(disk.bytes("/b/one"), Some(&b"11111"[..]));
    assert!(!disk.has("/b/two"), "the copy that did not fit is not there at all");
    let mut none = FakeDisk::new(0).with("/a/one", b"1");
    let mut s = showing("/b/", &[]);
    s.clipboard = vec![clip("/a/one")];
    assert_eq!(paste_on(&mut none, &mut s), FULL);
}

#[test]
fn a_paste_into_a_read_only_disk_says_it_can_only_be_read() {
    let mut disk = FakeDisk::new(64).with("/a/one", b"1").serving_read_only("/pkg");
    let mut s = showing("/pkg/", &[]);
    s.clipboard = vec![clip("/a/one")];
    assert_eq!(paste_on(&mut disk, &mut s), CAN_ONLY_READ);
    assert!(!disk.has("/pkg/one"));
}

#[test]
fn a_duplicate_on_a_full_disk_says_so_and_makes_no_copy() {
    let mut disk = FakeDisk::new(2).with("/docs/big", b"0123456789");
    let mut s = showing("/docs/", &[("/docs/big", false)]);
    assert_eq!(duplicate_on(&mut disk, &mut s), FULL);
    assert_eq!(disk.entries.len(), 1);
    assert!(s.undo.is_empty());
}

#[test]
fn permissions_on_a_read_only_disk_say_it_can_only_be_read() {
    let mut disk = FakeDisk::new(8).with("/pkg/a.bin", b"a").serving_read_only("/pkg");
    let mut s = showing("/pkg/", &[("/pkg/a.bin", false)]);
    assert_eq!(toggle_on(&mut disk, &mut s), CAN_ONLY_READ);
    assert!(disk.modes.is_empty());
}

#[test]
fn an_undo_on_a_read_only_disk_says_it_can_only_be_read() {
    let mut disk = FakeDisk::new(8).with("/pkg/a.bin", b"a").serving_read_only("/pkg");
    let mut s = showing("/pkg/", &[]);
    s.undo.push(Op::Unlink { path: "/pkg/a.bin".into() });
    assert_eq!(undo_on(&mut disk, &mut s), CAN_ONLY_READ);
    assert!(disk.has("/pkg/a.bin"));
}

fn tagged() -> State {
    let mut s = showing("/", &[]);
    s.meta_loaded = true;
    s.tags.add("/docs/plan.txt", "work");
    s
}

/// Where Files keeps its tags (store_meta.rs, `TAGS_KEY`).
const TAGS: &str = "/.files/tags";
const STAGED: &str = "/.files/tags.new";

#[test]
fn tags_saved_to_a_full_disk_keep_the_file_there_whole() {
    let mut disk = FakeDisk::new(0).with(TAGS, b"the tags kept");
    assert_eq!(save_on(&mut disk, &tagged()), Err(NO_SPACE));
    assert_eq!(disk.bytes(TAGS), Some(&b"the tags kept"[..]), "not cut, not emptied");
    assert!(!disk.has(STAGED), "nothing is left beside it");
}

#[test]
fn tags_saved_to_a_read_only_disk_are_refused_and_kept() {
    let mut disk = FakeDisk::new(256).with(TAGS, b"the tags kept").serving_read_only("/.files");
    assert_eq!(save_on(&mut disk, &tagged()), Err(READ_ONLY));
    assert_eq!(disk.bytes(TAGS), Some(&b"the tags kept"[..]));
}

#[test]
fn tags_that_fit_replace_the_file_whole_and_leave_nothing_beside() {
    let s = tagged();
    let mut disk = FakeDisk::new(4096).with(TAGS, b"old").with(STAGED, b"left by a save cut short");
    assert_eq!(save_on(&mut disk, &s), Ok(()));
    assert_eq!(disk.bytes(TAGS), Some(&s.tags.to_blob()[..]));
    assert!(!disk.has(STAGED));
}

fn cut(path: &str) -> Clip {
    Clip { path: path.into(), is_dir: false, cut: true }
}

/// A store at /docs beside a second drive at /stick with no room left, and
/// the tools tree /pkg served read only.
fn two_drives() -> FakeDisk {
    FakeDisk::new(1 << 20)
        .with("/docs/a.txt", b"aaaa")
        .with("/docs/b.txt", b"bbbb")
        .with("/pkg/tool.bin", b"tool")
        .with_full_drive("/stick")
        .serving_read_only("/pkg")
}

#[test]
fn a_copy_or_a_move_to_a_full_drive_says_full_and_leaves_the_source() {
    for clips in [vec![clip("/docs/a.txt")], vec![cut("/docs/a.txt")]] {
        let mut disk = two_drives();
        let mut s = showing("/stick/", &[]);
        s.clipboard = clips;
        assert_eq!(paste_on(&mut disk, &mut s), FULL);
        assert!(!disk.has("/stick/a.txt"), "no part of it is on the full drive");
        assert_eq!(disk.bytes("/docs/a.txt"), Some(&b"aaaa"[..]), "the source is as it was");
        assert!(s.undo.is_empty());
    }
}

#[test]
fn a_move_into_or_out_of_a_read_only_drive_leaves_the_source() {
    let mut disk = two_drives();
    let mut s = showing("/pkg/", &[]);
    s.clipboard = vec![cut("/docs/a.txt")];
    assert_eq!(paste_on(&mut disk, &mut s), CAN_ONLY_READ);
    assert!(!disk.has("/pkg/a.txt"));
    assert_eq!(disk.bytes("/docs/a.txt"), Some(&b"aaaa"[..]));
    let mut s = showing("/docs/", &[]);
    s.clipboard = vec![cut("/pkg/tool.bin")];
    assert_eq!(paste_on(&mut disk, &mut s), CAN_ONLY_READ);
    assert!(!disk.has("/docs/tool.bin"));
    assert_eq!(disk.bytes("/pkg/tool.bin"), Some(&b"tool"[..]), "the read-only file stays");
    // A copy out of the read-only drive is a read, and is made.
    s.clipboard = vec![clip("/pkg/tool.bin")];
    assert_eq!(paste_on(&mut disk, &mut s), b"pasted");
    assert_eq!(disk.bytes("/docs/tool.bin"), Some(&b"tool"[..]));
}

#[test]
fn a_move_of_several_where_one_is_read_only_moves_the_rest_and_says_so() {
    let mut disk = two_drives();
    let mut s = showing("/docs/sub/", &[]);
    s.clipboard = vec![cut("/pkg/tool.bin"), cut("/docs/b.txt")];
    assert_eq!(paste_on(&mut disk, &mut s), SOME_CAN_ONLY_READ);
    assert_eq!(disk.bytes("/pkg/tool.bin"), Some(&b"tool"[..]));
    assert_eq!(disk.bytes("/docs/sub/b.txt"), Some(&b"bbbb"[..]));
    assert!(!disk.has("/docs/b.txt"), "the one that could move moved whole");
}

/// The store at /docs, and a stick at /stick pulled out with a file on it.
fn pulled_stick() -> FakeDisk {
    FakeDisk::new(1 << 20)
        .with("/docs/a.txt", b"aaaa")
        .with("/stick/photo.jpg", b"jpeg")
        .with_pulled_drive("/stick")
}

#[test]
fn a_copy_or_a_move_off_a_pulled_stick_says_so_and_makes_nothing() {
    for clips in [vec![clip("/stick/photo.jpg")], vec![cut("/stick/photo.jpg")]] {
        let mut disk = pulled_stick();
        let mut s = showing("/docs/", &[]);
        s.clipboard = clips;
        assert_eq!(paste_on(&mut disk, &mut s), GONE);
        assert!(!disk.has("/docs/photo.jpg"), "nothing half made in the store");
        assert_eq!(disk.bytes("/stick/photo.jpg"), Some(&b"jpeg"[..]), "the stick's file stays");
        assert!(s.undo.is_empty());
    }
}

#[test]
fn a_paste_of_several_with_one_on_a_pulled_stick_pastes_the_rest_and_says_so() {
    let mut disk = pulled_stick();
    let mut s = showing("/docs/sub/", &[]);
    s.clipboard = vec![clip("/stick/photo.jpg"), clip("/docs/a.txt")];
    assert_eq!(paste_on(&mut disk, &mut s), SOME_GONE);
    assert_eq!(disk.bytes("/docs/sub/a.txt"), Some(&b"aaaa"[..]));
    assert!(!disk.has("/docs/sub/photo.jpg"));
}

#[test]
fn a_delete_on_a_pulled_stick_says_so_and_keeps_the_undo() {
    let mut disk = pulled_stick();
    let mut s = showing("/stick/", &[("/stick/photo.jpg", false)]);
    s.undo.push(Op::Unlink { path: "/docs/kept".into() });
    assert_eq!(commit_on(&mut disk, &mut s, PromptKind::Delete, "y"), GONE);
    assert!(disk.has("/stick/photo.jpg"));
    assert!(!s.undo.is_empty());
}

#[test]
fn a_paste_where_nothing_could_be_done_says_nothing_was_pasted() {
    let mut disk = FakeDisk::new(64);
    let mut s = showing("/docs/", &[]);
    s.clipboard = vec![clip("/docs/vanished.txt")];
    assert_eq!(paste_on(&mut disk, &mut s), b"nothing was pasted");
}
