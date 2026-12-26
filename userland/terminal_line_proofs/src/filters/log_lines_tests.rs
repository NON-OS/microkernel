// NONOS Operating System (AGPL-3.0-or-later)
//! `log`'s choice of lines and what it says again on serial: lines naming a
//! word, any case, or the newest when none is given; never one it said
//! itself, so a second `log` does not print the first one's lines again.

use super::log_lines::{said, shown_with, NEWEST, SAID};

/// The console alone, before any census.
fn shown<'a>(text: &'a [u8], words: &[&[u8]]) -> Vec<&'a [u8]> {
    shown_with(text, b"", words)
}

#[test]
fn the_words_pick_their_lines_in_any_case() {
    let text = b"[ACPI] power button: polled\r\n[SMP-PROOF] cpu_count=8 PASS\n\n[HDA] ready\n";
    let got = shown(text, &[b"acpi", b"smp"]);
    assert_eq!(got, [&b"[ACPI] power button: polled"[..], b"[SMP-PROOF] cpu_count=8 PASS"]);
}

#[test]
fn a_line_log_said_is_never_shown_again() {
    let first = b"[ACPI] power button: polled\n";
    let mut text = first.to_vec();
    text.extend_from_slice(&said(b"[ACPI] power button: polled"));
    assert_eq!(shown(&text, &[b"ACPI"]), [&b"[ACPI] power button: polled"[..]]);
    assert!(said(b"x").starts_with(SAID) && said(b"x").ends_with(b"x\n"));
}

#[test]
fn with_no_word_the_newest_lines_are_shown() {
    let text: Vec<u8> = (0..NEWEST + 5).flat_map(|i| format!("line {i}\n").into_bytes()).collect();
    let got = shown(&text, &[]);
    assert_eq!(got.len(), NEWEST);
    assert_eq!(got[0], b"line 5");
}

#[test]
fn a_census_the_tail_let_go_is_still_shown_and_one_it_holds_is_shown_once() {
    let census = b"[CENSUS] audio up expected=1 up=1\n[CENSUS] summary up=5 absent=6\n";
    // A long boot: the tail holds the summary no more.
    let tail = b"[SHELL] lock screen up\n[CENSUS] audio up expected=1 up=1\n";
    let got = shown_with(tail, census, &[b"CENSUS"]);
    let want: [&[u8]; 2] =
        [b"[CENSUS] audio up expected=1 up=1", b"[CENSUS] summary up=5 absent=6"];
    assert_eq!(got, want);
    // Before any census, or with the tail holding all of it, nothing is added.
    assert_eq!(shown_with(tail, b"", &[b"CENSUS"]), shown(tail, &[b"CENSUS"]));
    assert_eq!(shown_with(census, census, &[]).len(), 2);
}
