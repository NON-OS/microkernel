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

//! The words the file commands give a refusal: strerror's, never a number,
//! the same words Linux's strerror gives each errno; and the lines
//! cd, cat, rm and ls say them in.

use crate::errmsg::{errmsg, read_refused};
use crate::fs_said::{cannot, said, strerror, told_words, ENOTDIR, VFS_ERRNOS};

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).expect("utf-8")
}

/// Linux's strerror, in glibc's words, of each errno the file commands may say. NONOS answers
/// with Linux's errno numbers, so their words are Linux's on any host: on
/// macOS errno 11 is EDEADLK and its words are another refusal's.
const LINUX: &[(i32, &str)] = &[
    (1, "Operation not permitted"),
    (2, "No such file or directory"),
    (5, "Input/output error"),
    (9, "Bad file descriptor"),
    (11, "Resource temporarily unavailable"),
    (12, "Cannot allocate memory"),
    (13, "Permission denied"),
    (16, "Device or resource busy"),
    (17, "File exists"),
    (19, "No such device"),
    (20, "Not a directory"),
    (21, "Is a directory"),
    (22, "Invalid argument"),
    (24, "Too many open files"),
    (27, "File too large"),
    (28, "No space left on device"),
    (30, "Read-only file system"),
    (36, "File name too long"),
    (39, "Directory not empty"),
    (90, "Message too long"),
];

#[test]
fn every_errno_is_said_as_strerror_says_it() {
    for &(n, words) in LINUX {
        assert_eq!(text(strerror(-n)), words, "errno {n}");
    }
}

/// On a glibc Linux host the table is held to the host's own strerror, so it
/// cannot drift from the words it stands for.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[test]
fn the_table_is_the_linux_hosts_strerror() {
    for &(n, words) in LINUX {
        let full = std::io::Error::from_raw_os_error(n).to_string();
        let host = full.rfind(" (os error ").map_or(full.as_str(), |at| &full[..at]);
        assert_eq!(words, host, "errno {n}");
    }
}

#[test]
fn no_word_is_a_number() {
    for n in -200..=0 {
        let w = strerror(n);
        assert!(!w.is_empty() && !w.iter().any(u8::is_ascii_digit), "errno {n}: {}", text(w));
    }
    assert_eq!(text(strerror(-77)), "Input/output error", "an errno without words is an I/O error");
}

#[test]
fn every_errno_vfs_names_is_its_own_and_reads_back() {
    // The arms of errmsg, read from its source: the errnos vfs answers with.
    let src = include_str!("../../../app_skeleton/src/clients/vfs/errmsg.rs");
    let body = &src[src.find("pub fn errmsg").unwrap()..src.find("pub fn read_refused").unwrap()];
    let arms: Vec<i32> = body
        .lines()
        .filter_map(|l| l.trim().split_once(" => ").map(|(k, _)| k.trim()))
        .filter_map(|k| k.parse().ok())
        .collect();
    assert_eq!(arms, VFS_ERRNOS, "VFS_ERRNOS is the errnos errmsg names");
    for e in VFS_ERRNOS {
        assert_ne!(errmsg(e), "operation failed");
        assert_eq!(told_words(errmsg(e), errmsg), strerror(e), "errno {e}");
    }
}

#[test]
fn a_failure_of_the_client_itself_is_said_plainly() {
    assert_eq!(text(told_words("vfs path invalid", errmsg)), "File name too long");
    // A read vfs refused is a failed read, or the device's own failure.
    assert_eq!(text(told_words(read_refused(-13), errmsg)), "Input/output error");
    assert_eq!(text(told_words(read_refused(-5), errmsg)), "Input/output error");
    for told in [
        "vfs stat failed",
        "vfs open failed",
        "vfs read failed",
        "vfs ipc failed",
        "operation failed",
    ] {
        assert_eq!(text(told_words(told, errmsg)), "Input/output error", "{told}");
    }
}

#[test]
fn each_command_says_it_in_its_own_line() {
    let none = strerror(-2);
    let refused = strerror(-13);
    assert_eq!(text(&said(b"cd", b"nowhere", none)), "cd: nowhere: No such file or directory");
    assert_eq!(
        text(&said(b"cd", b"notes.txt", strerror(ENOTDIR))),
        "cd: notes.txt: Not a directory"
    );
    assert_eq!(text(&said(b"cat", b"/etc/shadow", refused)), "cat: /etc/shadow: Permission denied");
    assert_eq!(text(&said(b"cat", b"docs", strerror(-21))), "cat: docs: Is a directory");
    assert_eq!(
        text(&cannot(b"rm", b"remove", b"gone.txt", none)),
        "rm: cannot remove 'gone.txt': No such file or directory"
    );
    assert_eq!(
        text(&cannot(b"rm", b"remove", b"/system", refused)),
        "rm: cannot remove '/system': Permission denied"
    );
    assert_eq!(
        text(&cannot(b"rm", b"remove", b"full", strerror(-39))),
        "rm: cannot remove 'full': Directory not empty"
    );
    assert_eq!(
        text(&crate::ls_missing::cannot_access(b"/locked/", refused)),
        "ls: cannot access '/locked': Permission denied"
    );
}

/// The file commands say every refusal through these words, never the
/// message of the vfs client as it came, and never a number.
#[test]
fn the_commands_say_their_refusals_through_strerror() {
    let cd = include_str!("../../../capsule_terminal/src/command/builtin/fs/cd.rs");
    let rm = include_str!("../../../capsule_terminal/src/command/builtin/fs/rm.rs");
    let read = include_str!("../../../capsule_terminal/src/command/builtin/fs/read_file.rs");
    let list = include_str!("../../../capsule_terminal/src/command/builtin/fs/ls_list.rs");
    assert!(cd.contains("writeln(&said(b\"cd\", &shown(target), why))"));
    assert!(cd.contains("Err(told) => told_words(told, vfs::errmsg),"));
    assert!(rm.contains("let line = cannot(b\"rm\", b\"remove\", &shown(arg), why);"));
    assert_eq!(rm.matches("told_words(").count(), 3, "rmdir, unlink and the stat");
    assert!(read.contains("writeln(&said(cmd, &shown(arg), why))"));
    assert!(read.contains("Err(ReadFailed::Refused(status)) => strerror(status),"));
    assert!(read.contains("Err(ReadFailed::Unread(told)) => told_words(told, vfs::errmsg),"));
    let cp = include_str!("../../../capsule_terminal/src/command/builtin/fs/cp.rs");
    let mv = include_str!("../../../capsule_terminal/src/command/builtin/fs/mv.rs");
    for src in [cp, mv] {
        assert!(src.contains("let why = told_words(told, vfs::errmsg);"));
    }
    let find = include_str!("../../../capsule_terminal/src/command/builtin/fs/find.rs");
    let tree = include_str!("../../../capsule_terminal/src/command/builtin/fs/tree.rs");
    // stat prints a size, so only its message is held to strerror's words.
    let stat = include_str!("../../../capsule_terminal/src/command/builtin/fs/stat.rs");
    assert!(!stat.contains(".as_bytes())") && stat.contains("Err(told) => told_words(told"));
    let all = [
        ("cd", cd),
        ("rm", rm),
        ("read_file", read),
        ("ls_list", list),
        ("cp", cp),
        ("mv", mv),
        ("find", find),
        ("tree", tree),
    ];
    for (name, src) in all {
        assert!(
            !src.contains(".as_bytes())") && !src.contains("format_u64"),
            "{name} says a raw message or a number"
        );
    }
    let cat = include_str!("../../../capsule_terminal/src/command/builtin/fs/cat.rs");
    assert!(cat.contains("slurp(state, b\"cat\", arg)"));
}
