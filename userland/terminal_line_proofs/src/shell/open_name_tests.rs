// NONOS Operating System (AGPL-3.0-or-later)
//! A typed name opens the app the shell lists under it, never a tool, and
//! each attempt leaves a `[TERM-OPEN]` line that names the label, the count
//! or the error, never what was typed.

use super::open_name::{named, outcome, unlisted, unnamed};

const ROOMS: [(u8, &[u8]); 5] =
    [(1, b"Calculator"), (2, b"Qwen"), (1, b"Image Viewer"), (1, b"City"), (3, b"My Notes")];

fn pick(verb: &[u8]) -> Option<&'static [u8]> {
    named(verb, ROOMS.iter().copied())
}

#[test]
fn a_name_picks_its_app() {
    assert_eq!(pick(b"city"), Some(&b"City"[..]));
    assert_eq!(pick(b"CITY"), Some(&b"City"[..]));
    assert_eq!(pick(b"image-viewer"), Some(&b"Image Viewer"[..]));
    assert_eq!(pick(b"image_viewer"), Some(&b"Image Viewer"[..]));
    assert_eq!(pick(b"mynotes"), Some(&b"My Notes"[..]), "an installed app opens");
    assert_eq!(pick(b"qwen"), None, "a tool is left to the Terminal");
    assert_eq!(pick(b"cit"), None);
    assert_eq!(pick(b""), None);
    assert_eq!(named(b"city", core::iter::empty()), None);
}

#[test]
fn each_attempt_leaves_a_line() {
    assert_eq!(
        outcome(b"City", true, b"City opened").bytes(),
        b"[TERM-OPEN] City opened: City opened\n"
    );
    assert_eq!(
        outcome(b"City", false, b"the desktop shell did not answer").bytes(),
        b"[TERM-OPEN] City not opened: the desktop shell did not answer\n"
    );
    assert_eq!(
        unlisted(b"the desktop shell answers only a Terminal window on its desktop").bytes(),
        &b"[TERM-OPEN] the list failed: the desktop shell answers only a Terminal window on its desktop\n"[..]
    );
    assert_eq!(unnamed(17).bytes(), b"[TERM-OPEN] no app by that name among 17 listed\n");
}

#[test]
fn shell_words_stay_on_one_line() {
    let line = outcome(b"City", false, b"two\nlines");
    assert_eq!(line.bytes(), b"[TERM-OPEN] City not opened: two lines\n");
}

#[test]
fn the_proofs_open_by_their_name_and_by_the_name_they_had() {
    let rooms: [(u8, &[u8]); 2] = [(0, b"Proofs"), (2, b"About")];
    for typed in [&b"proofs"[..], b"Proofs", b"about", b"ABOUT"] {
        assert_eq!(named(typed, rooms.iter().copied()), Some(&b"Proofs"[..]));
    }
}
