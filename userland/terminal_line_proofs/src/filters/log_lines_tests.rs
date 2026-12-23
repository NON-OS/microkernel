// NONOS Operating System (AGPL-3.0-or-later)
//! `log`'s choice of lines and what it says again on serial: lines naming a
//! word, any case, or the newest when none is given; never one it said
//! itself, so a second `log` does not print the first one's lines again.

use super::log_lines::{said, shown, NEWEST, SAID};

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
