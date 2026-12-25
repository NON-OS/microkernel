// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! What is on disk after a session, read back from the record the browser
//! writes (`/home/.browser/state.bin`), built as `store::save` builds it:
//! merged with what was there, padded to its fixed length. A session that
//! only browses never writes it; one that keeps a bookmark writes no visit,
//! no way back, no download and no page load; and once the bookmarks are
//! removed, none is read back, even merged with the record that held them.

use std::fs;
use std::path::Path;

use crate::browser::shell::downloads::push;
use crate::browser::shell::route::Route;
use crate::browser::shell::store::decode::decode;
use crate::browser::shell::store::merge::{merge, Removed};
use crate::browser::shell::store::record::fixed;
use crate::browser::shell::store::Persisted;
use crate::browser::shell::types::{DlState, Visit};
use crate::browser::shell::Shell;

const VISITED: [&str; 3] =
    ["https://visited.example/a?q=1", "http://10.0.2.2/b", "https://other.example/c"];
const KEPT: &str = "https://kept.example/";

/// The bytes a save writes over `disk` for `shell`, as store/save.rs does.
fn written(disk: &[u8], shell: &Shell) -> Vec<u8> {
    let removed = Removed { bookmarks: &shell.removed_bookmarks, groups: &shell.removed_groups };
    fixed(&mut merge(decode(disk), shell.persisted(), removed))
}

fn holds(bytes: &[u8], what: &str) -> bool {
    bytes.windows(what.len()).any(|w| w == what.as_bytes())
}

/// A window that went to each of `VISITED`, downloaded from one, and kept
/// `KEPT` as a bookmark.
fn browsed() -> Shell {
    let mut shell = Shell::default();
    for (i, url) in VISITED.iter().enumerate() {
        let host = url.split('/').nth(2).unwrap_or("").into();
        let at_ms = i as i64;
        shell.visits.push(Visit {
            url: (*url).into(),
            title: "a page".into(),
            host,
            at_ms,
            route: Route::Tor,
        });
    }
    push(&mut shell.downloads, "https://visited.example/file.zip", 4096, 9, DlState::Saved);
    shell.toggle_bookmark(KEPT, "Kept", 10);
    shell
}

#[test]
fn the_record_holds_the_bookmark_kept_and_nothing_of_where_the_window_went() {
    let shell = browsed();
    let bytes = written(&fixed(&mut Persisted::default()), &shell);
    assert!(holds(&bytes, KEPT), "the bookmark the person kept");
    for url in VISITED {
        let host = url.split('/').nth(2).unwrap();
        assert!(!holds(&bytes, host), "{host} on disk");
    }
    assert!(!holds(&bytes, "file.zip") && !holds(&bytes, "a page"));
    assert_eq!(decode(&bytes).bookmarks.len(), 1);
}

#[test]
fn bookmarks_removed_are_not_read_back_even_merged_with_the_old_record() {
    let mut shell = browsed();
    let before = written(&fixed(&mut Persisted::default()), &shell);
    assert!(holds(&before, KEPT));
    shell.remove_all_bookmarks();
    shell.visits.clear();
    let after = written(&before, &shell);
    assert!(!holds(&after, KEPT), "the removed bookmark is gone from the record");
    assert!(decode(&after).bookmarks.is_empty());
    assert_eq!(after.len(), before.len(), "the same length: nothing of the old shows past it");
    /* The next window loads it, and keeps it removed. */
    let mut next = Shell::default();
    next.apply(decode(&after));
    assert!(next.bookmarks.is_empty());
}

fn source(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src/browser");
    fs::read_to_string(root.join(rel)).expect(rel)
}

fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).unwrap().map(Result::unwrap) {
        let p = e.path();
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/* The record is written only when the person keeps something: a bookmark,
 * a setting, a tab group, the reader's choices. Browsing, clearing history
 * and closing the window write nothing, so a session that only browses
 * leaves nothing on disk. */
#[test]
fn only_what_the_person_keeps_writes_the_record() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_browser/src/browser");
    let mut all = Vec::new();
    files(&root, &mut all);
    let mut callers: Vec<(String, usize)> = all
        .iter()
        .filter_map(|p| {
            let n = fs::read_to_string(p).unwrap().matches("store::sync(shell)").count();
            let rel = p.strip_prefix(&root).unwrap().display().to_string();
            (n > 0).then_some((rel, n))
        })
        .collect();
    callers.sort();
    let want = [
        ("event/list_rows.rs", 1),      // a bookmark row removed
        ("event/on_reader.rs", 1),      // the reader's choices
        ("event/window_buttons.rs", 1), // the star
        ("settings/act.rs", 1),         // a setting changed
        ("settings/privacy.rs", 1),     // Remove all bookmarks, second click
        ("settings/search_act.rs", 1),  // the search engine
        ("tab_groups.rs", 3),           // a group made, renamed or closed
    ];
    let want: Vec<(String, usize)> = want.iter().map(|(f, n)| (String::from(*f), *n)).collect();
    assert_eq!(callers, want);
    let privacy = source("settings/privacy.rs");
    let clear = &privacy[privacy.find("fn clear_history").unwrap()..];
    let clear = &clear[..clear.find("\n}\n").unwrap()];
    assert!(!clear.contains("store::") && !clear.contains("vfs::"), "clearing writes nothing");
    let sync = source("shell/store/sync.rs");
    assert!(sync.contains("super::save::save(shell.persisted(), removed)"));
}
