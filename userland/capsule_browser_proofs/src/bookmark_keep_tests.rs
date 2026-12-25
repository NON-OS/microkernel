// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! A bookmark from the person's press to the next window: the star adds
//! it, the Bookmarks page lists it newest first, the record written for
//! that press holds it, and a window opened later lists it again; a row's
//! remove takes it out of the list and of the record. The line under the
//! Bookmarks title says how many are saved, and on a boot that keeps
//! nothing, that they go at shutdown.

use crate::browser::pages::header::bookmarks_note;
use crate::browser::shell::listing::bookmark_rows;
use crate::browser::shell::store::decode::decode;
use crate::browser::shell::store::merge::{merge, Removed};
use crate::browser::shell::store::record::fixed;
use crate::browser::shell::store::Persisted;
use crate::browser::shell::Shell;

/// The bytes a save writes over `disk` for `shell`, as store/save.rs does.
fn written(disk: &[u8], shell: &Shell) -> Vec<u8> {
    let removed = Removed { bookmarks: &shell.removed_bookmarks, groups: &shell.removed_groups };
    fixed(&mut merge(decode(disk), shell.persisted(), removed))
}

fn urls(shell: &Shell) -> Vec<&str> {
    bookmark_rows(shell).into_iter().map(|i| shell.bookmarks[i].url.as_str()).collect()
}

#[test]
fn a_bookmark_added_is_listed_kept_and_listed_again_until_removed() {
    let mut shell = Shell::default();
    shell.toggle_bookmark("https://first.example/", "First", 1);
    shell.toggle_bookmark("https://second.example/", "Second", 2);
    assert_eq!(urls(&shell), ["https://second.example/", "https://first.example/"]);
    let disk = written(&fixed(&mut Persisted::default()), &shell);
    let mut next = Shell::default();
    next.apply(decode(&disk));
    assert_eq!(urls(&next), urls(&shell), "the next window lists them in the same order");
    assert_eq!(next.bookmarks[1].title, "Second");
    next.toggle_bookmark("https://first.example/", "", 0);
    assert_eq!(urls(&next), ["https://second.example/"]);
    let after = written(&disk, &next);
    let mut third = Shell::default();
    third.apply(decode(&after));
    assert_eq!(urls(&third), ["https://second.example/"], "a removed one is not read back");
}

#[test]
fn the_title_line_says_how_many_and_until_when() {
    assert_eq!(bookmarks_note(3, Some(true)), "3 saved");
    assert_eq!(bookmarks_note(0, None), "0 saved");
    assert_eq!(
        bookmarks_note(1, Some(false)),
        "1 saved until shutdown: this boot keeps nothing on disk"
    );
}
