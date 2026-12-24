// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! A download that was not saved says why, short enough for its row, and
//! what to do, in plain words, for every cause a save or the queue gives:
//! the file server's refusals, the disk full, too large and the backlog.

use crate::browser::shell::dl_line::status_line;
use crate::browser::shell::dl_words::{cause, next, BACKLOG, OFFLINE, TOO_LARGE};
use crate::browser::shell::downloads::{push_failed, MAX_SAVE};

/// Every cause the browser records: its own, and every refusal the file
/// server client gives a write.
const CODES: [&str; 18] = [
    TOO_LARGE,
    BACKLOG,
    OFFLINE,
    "not found",
    "input/output error",
    "bad handle",
    "try again",
    "access denied",
    "busy",
    "already exists",
    "not a directory",
    "is a directory",
    "invalid request",
    "no space left",
    "directory not empty",
    "operation failed",
    "vfs path invalid",
    "vfs reply short",
];

#[test]
fn each_cause_has_plain_words_and_a_next_step() {
    for code in CODES {
        let (why, then) = (cause(code), next(&cause(code)));
        assert!(why.len() <= 32, "{code}: {why:?} is too long for the row");
        assert!(why.starts_with(char::is_uppercase) && !why.ends_with('.'), "{code}: {why:?}");
        assert!(then.starts_with(char::is_uppercase) && !then.ends_with('.'), "{code}: {then:?}");
        assert!(!why.contains("vfs") && !then.contains("vfs"), "{code}: names the service");
    }
}

#[test]
fn the_causes_a_person_can_act_on_say_what_to_do() {
    let says = [
        (TOO_LARGE, "Larger than 4 MB", "Only files up to 4 MB can be downloaded"),
        (BACKLOG, "Too many at once", "Try again once the others are saved"),
        (OFFLINE, "The file store is not running", "Download it again in a moment"),
        ("no space left", "The disk is full", "Free some space, then download it again"),
        ("access denied", "The Downloads folder refused it", "/home/Downloads"),
        ("busy", "The file store was busy", "in a moment"),
        ("try again", "The file store was busy", "in a moment"),
    ];
    for (code, why, then) in says {
        assert_eq!(cause(code), why, "{code}");
        assert!(next(why).contains(then), "{code}: {}", next(why));
    }
    assert_eq!(MAX_SAVE, 4 << 20, "the save cap is the fetch cap");
}

#[test]
fn a_failed_line_gives_the_cause_and_the_step() {
    let mut l = Vec::new();
    push_failed(&mut l, "https://h.com/a.iso", 9, 0, "no space left");
    let want = "a.iso not saved: The disk is full. Free some space, then download it again.";
    assert_eq!(status_line(&l[0]), want);
}

/// Every way a capsule can start a program or have a file opened.
const OPENERS: [&str; 4] = ["mk_spawn_instance", "mk_foreign_spawn", "OP_OPEN_WITH", "open_with"];

fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().map(Result::unwrap) {
        let p = e.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn nothing_the_browser_saves_is_opened_by_it() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_browser/src");
    let mut files = Vec::new();
    sources(std::path::Path::new(root), &mut files);
    assert!(files.len() > 100, "the browser's sources are read: {}", files.len());
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for word in OPENERS {
            assert!(!text.contains(word), "{} calls {word}", f.display());
        }
    }
}
