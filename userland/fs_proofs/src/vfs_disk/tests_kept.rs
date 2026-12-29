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

//! OP_STORE_KEPT: the children of a folder the disk keeps, each said kept as
//! in memory or with other bytes, and nothing a listing of the folder would
//! not show.

use nonos_libc::set_keeping;

use super::fixture::{image, install, Layout};
use super::tests_tool_persist::persist;
use crate::files_fixture::{put, PID};
use crate::protocol::{decode_request, HDR_LEN, OP_STORE_KEPT};
use crate::store::Store;
use crate::vfs_handlers::store_kept::store_kept;

/// The status and body of OP_STORE_KEPT of `dir` as `pid` asks it.
fn kept(s: &mut Store, dir: &str, pid: u32) -> (i32, Vec<(u8, String)>) {
    let payload = [&pid.to_le_bytes()[..], &[dir.len() as u8], dir.as_bytes()].concat();
    let len = (payload.len() as u32).to_le_bytes();
    let head = [&0x4E4F_5646u32.to_le_bytes()[..], &[1, 0], &OP_STORE_KEPT.to_le_bytes()];
    let b = [&head.concat()[..], &[0; 8], &len, &payload].concat();
    let rx = store_kept(s, decode_request(&b).expect("a well formed frame"), pid);
    let status = i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status word"));
    let mut body = &rx[HDR_LEN + 4..];
    let mut out = Vec::new();
    while let [how, n, rest @ ..] = body {
        let n = usize::from(*n);
        out.push((*how, String::from_utf8(rest[..n].to_vec()).expect("a name")));
        body = &rest[n..];
    }
    (status, out)
}

fn home(s: &mut Store) {
    for dir in ["/home", "/home/nonos", "/home/nonos/notes"] {
        s.mkdir(dir, PID).expect("mkdir");
    }
}

#[test]
fn a_kept_file_is_said_kept_and_a_file_never_kept_is_not_named() {
    set_keeping(true);
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    home(&mut s);
    put(&mut s, "/home/nonos/a.txt", b"first");
    put(&mut s, "/home/nonos/b.txt", b"never kept");
    assert_eq!(kept(&mut s, "/home/nonos", PID), (0, vec![]), "nothing kept yet");
    assert_eq!(persist(&mut s, "/home/nonos/a.txt"), 0);
    assert_eq!(kept(&mut s, "/home/nonos", PID), (0, vec![(1, String::from("a.txt"))]));
    set_keeping(false);
}

#[test]
fn a_kept_file_written_since_is_said_kept_with_other_bytes() {
    set_keeping(true);
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    home(&mut s);
    put(&mut s, "/home/nonos/a.txt", b"first");
    assert_eq!(persist(&mut s, "/home/nonos/a.txt"), 0);
    put(&mut s, "/home/nonos/a.txt", b"second, not kept");
    assert_eq!(kept(&mut s, "/home/nonos", PID), (0, vec![(2, String::from("a.txt"))]));
    assert_eq!(persist(&mut s, "/home/nonos/a.txt"), 0, "kept again");
    assert_eq!(kept(&mut s, "/home/nonos", PID), (0, vec![(1, String::from("a.txt"))]));
    set_keeping(false);
}

#[test]
fn only_the_children_of_the_folder_are_named_not_its_grandchildren() {
    set_keeping(true);
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    home(&mut s);
    put(&mut s, "/home/nonos/notes/deep.txt", b"below");
    put(&mut s, "/home/nonos/top.txt", b"here");
    assert_eq!(persist(&mut s, "/home/nonos/notes/deep.txt"), 0);
    assert_eq!(persist(&mut s, "/home/nonos/top.txt"), 0);
    assert_eq!(kept(&mut s, "/home/nonos", PID), (0, vec![(1, String::from("top.txt"))]));
    assert_eq!(kept(&mut s, "/home/nonos/notes/", PID), (0, vec![(1, String::from("deep.txt"))]));
    assert_eq!(kept(&mut s, "/home/non", PID), (0, vec![]), "a name that only begins so");
    set_keeping(false);
}

#[test]
fn a_record_without_its_file_in_memory_is_not_named() {
    let files = [("/home/nonos/gone.txt", &b"kept on an earlier boot"[..])];
    install(&image(&files, Layout::Installer));
    let mut s = Store::new();
    home(&mut s);
    assert_eq!(kept(&mut s, "/home/nonos", PID), (0, vec![]));
}

#[test]
fn an_empty_folder_name_is_refused() {
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    home(&mut s);
    let (status, _) = kept(&mut s, "", PID);
    assert_ne!(status, 0, "an empty folder name");
}

#[test]
fn a_private_file_of_another_is_not_named_to_a_caller_it_is_hidden_from() {
    set_keeping(true);
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    s.mkdir("/linux-private", PID).expect("mkdir");
    put(&mut s, "/linux-private/key", b"of its maker");
    assert_eq!(persist(&mut s, "/linux-private/key"), 0);
    assert_eq!(kept(&mut s, "/linux-private", PID), (0, vec![(1, String::from("key"))]));
    assert_eq!(kept(&mut s, "/linux-private", PID + 1), (0, vec![]), "another caller");
    set_keeping(false);
}

#[test]
fn the_reply_reads_back_through_the_client_and_a_cut_short_entry_ends_it() {
    use crate::fm_logic::kept_body::{kept_body, KeptAs};
    set_keeping(true);
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    home(&mut s);
    put(&mut s, "/home/nonos/a.txt", b"first");
    put(&mut s, "/home/nonos/b.txt", b"second");
    assert_eq!(persist(&mut s, "/home/nonos/a.txt"), 0);
    assert_eq!(persist(&mut s, "/home/nonos/b.txt"), 0);
    put(&mut s, "/home/nonos/b.txt", b"second, changed");
    let payload = [&PID.to_le_bytes()[..], &[11], b"/home/nonos"].concat();
    let len = (payload.len() as u32).to_le_bytes();
    let head = [&0x4E4F_5646u32.to_le_bytes()[..], &[1, 0], &OP_STORE_KEPT.to_le_bytes()];
    let b = [&head.concat()[..], &[0; 8], &len, &payload].concat();
    let rx = store_kept(&mut s, decode_request(&b).expect("a frame"), PID);
    let body = &rx[HDR_LEN + 4..];
    let want = vec![(b"a.txt".to_vec(), KeptAs::Same), (b"b.txt".to_vec(), KeptAs::Older)];
    assert_eq!(kept_body(body), want);
    assert_eq!(kept_body(&body[..body.len() - 1]), want[..1].to_vec(), "a name cut short");
    assert_eq!(kept_body(&[9, 1, b'x']), vec![], "a way of standing it does not know");
    assert_eq!(kept_body(&[1, 0]), vec![], "an empty name");
    set_keeping(false);
}

#[test]
fn a_folder_holding_all_the_disk_can_keep_is_named_whole_in_one_reply() {
    use nonos_disk_map::{MAX_ENTRIES, NAME_LEN};
    set_keeping(true);
    let base = "/home/nonos/";
    // The longest names a record takes, as many as the disk keeps.
    let names: Vec<String> = (0..MAX_ENTRIES)
        .map(|i| format!("{i:04}{}", "x".repeat(NAME_LEN - base.len() - 4)))
        .collect();
    let files: Vec<(String, Vec<u8>)> =
        names.iter().map(|n| (format!("{base}{n}"), vec![b'k'])).collect();
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(p, d)| (p.as_str(), d.as_slice())).collect();
    install(&image(&refs, Layout::Installer));
    let mut s = Store::new();
    home(&mut s);
    for (path, data) in &files {
        put(&mut s, path, data);
    }
    let (status, said) = kept(&mut s, "/home/nonos", PID);
    assert_eq!(status, 0);
    assert_eq!(said.len(), MAX_ENTRIES, "none left out of the reply");
    assert!(said.iter().all(|(how, _)| *how == 1), "each said kept as it is");
    set_keeping(false);
}
