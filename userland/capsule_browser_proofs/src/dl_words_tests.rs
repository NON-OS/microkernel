// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! A download that was not saved says why, short enough for its row, and
//! what to do, in plain words, for every cause a save or the queue gives:
//! the file server's refusals, the disk full, too large and the backlog.

use crate::browser::shell::dl_line::status_line;
use crate::browser::shell::dl_words::{
    cause, cut_off, next, unkept, BACKLOG, DISK_FULL, OFFLINE, TOO_LARGE, UNASKED,
};
use crate::browser::shell::downloads::{cut, push_failed, unasked, MAX_SAVE};

/// Every cause the browser records: its own, and every refusal the file
/// server client gives a write.
const CODES: [&str; 22] = [
    TOO_LARGE,
    BACKLOG,
    OFFLINE,
    UNASKED,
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
    "read-only",
    "drive removed",
    "vfs short write",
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
        (UNASKED, "The page started it, not you", "Follow its link yourself"),
        (OFFLINE, "The file store is not running", "Download it again in a moment"),
        ("no space left", "The disk is full", "Free some space, then download it again"),
        ("access denied", "The Downloads folder refused it", "/home/Downloads"),
        ("busy", "The file store was busy", "in a moment"),
        ("try again", "The file store was busy", "in a moment"),
        ("read-only", "The disk can only be read", "once the disk can be written to"),
        ("drive removed", "The disk was taken out", "Put the disk back"),
        ("vfs short write", "The disk took only part of it", "check the disk"),
        ("already exists", "Every free name was taken", "Download it again"),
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

fn head(fields: &str, body: &[u8]) -> Vec<u8> {
    let mut raw = format!("HTTP/1.1 200 OK\r\n{fields}\r\n").into_bytes();
    raw.extend_from_slice(body);
    raw
}

#[test]
fn a_download_cut_off_is_listed_with_what_came_and_nothing_kept() {
    let zip = head("Content-Type: application/zip\r\nContent-Length: 3145728\r\n", &[7; 1536]);
    let d = cut("https://h.com/a.zip".into(), &zip).expect("a download");
    assert_eq!(
        (d.bytes, d.body.as_ref().err().map(String::as_str)),
        (1536, Some("Cut off at 1 KB of 3.0 MB"))
    );
    let mut l = Vec::new();
    push_failed(&mut l, &d.url, d.bytes, 0, d.body.as_ref().unwrap_err());
    let want = "a.zip not saved: Cut off at 1 KB of 3.0 MB. Download it again.";
    assert_eq!(status_line(&l[0]), want);
    /* No length declared: what came is all it can say. */
    assert_eq!(cut_off(2048, None), "Cut off at 2 KB");
    let chunked = head("Content-Type: image/png\r\nTransfer-Encoding: chunked\r\n", b"4\r\nab");
    assert_eq!(
        cut("u".into(), &chunked).map(|d| d.body.err()),
        Some(Some("Cut off at 5 B".into()))
    );
}

#[test]
fn a_page_or_a_failed_status_cut_off_is_not_a_download() {
    for raw in [
        head("Content-Type: text/html\r\nContent-Length: 99\r\n", b"<p>"),
        head("Content-Length: 99\r\n", b"PK"),
        head("Content-Type: application/json\r\nContent-Length: 99\r\n", b"{"),
        b"HTTP/1.1 404 Not Found\r\nContent-Type: application/zip\r\n\r\nPK".to_vec(),
        b"HTTP/1.1 200 OK\r\nContent-Type: application/zip".to_vec(),
    ] {
        assert!(cut("u".into(), &raw).is_none(), "{:?}", String::from_utf8_lossy(&raw));
    }
}

/// A save the disk has no room for is refused, and its copy in memory goes
/// with it; an amnesic boot or no disk keeps the copy for this boot.
#[test]
fn a_full_disk_refuses_the_save_and_keeps_no_file() {
    assert_eq!(unkept(Err(DISK_FULL)), Some("no space left"));
    assert_eq!(cause(DISK_FULL), "The disk is full");
    for kept in [Ok(()), Err("access denied"), Err("drive removed"), Err("vfs ipc failed")] {
        assert_eq!(unkept(kept), None, "{kept:?}");
    }
    assert_eq!(nonos_app_skeleton::clients::vfs::errmsg(-28), DISK_FULL);
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_browser/src/browser/shell");
    let save = std::fs::read_to_string(format!("{src}/save_dl.rs")).unwrap();
    let vfs = std::fs::read_to_string(format!("{src}/save_vfs.rs")).unwrap();
    assert!(!vfs.contains("vfs::write_file("), "a name is only ever taken new");
    let refused = "if let Some(err) = unkept(kept) {\n            \
                   folder.remove(&file);\n            return Err(err);";
    assert!(save.contains(refused), "a refused keep removes the copy");
    assert!(vfs.contains("let _ = vfs::unlink(self.pid, self.path(name).as_bytes());"));
    let skel = concat!(env!("CARGO_MANIFEST_DIR"), "/../app_skeleton/src/clients/vfs");
    let write = std::fs::read_to_string(format!("{skel}/write_file.rs")).unwrap();
    assert!(write.contains(
        "if result.is_err() && flags & super::types::O_EXCL != 0 {\n        \
         let _ = super::unlink::unlink(owner_pid, path);"
    ));
}

#[test]
fn a_file_a_script_sent_the_tab_to_is_listed_and_nothing_kept() {
    let d = unasked(String::from("https://h.com/tracker.bin"), 2048);
    assert_eq!((d.bytes, d.body.as_ref().err().map(String::as_str)), (2048, Some(UNASKED)));
    let mut l = Vec::new();
    push_failed(&mut l, &d.url, d.bytes, 0, UNASKED);
    let want = "tracker.bin not saved: The page started it, not you. Follow its link yourself to \
                download it.";
    assert_eq!(status_line(&l[0]), want);
}
