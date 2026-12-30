// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The words the loader shows. Every byte string in its source (the strings
//! it draws, logs to the splash and hands the refusal card) is free of the
//! apostrophe s, possessive or contraction, and the release it names is the
//! one the repository VERSION file holds.

use std::path::Path;

use boot_screen_proofs::display::boot::ledger::version_seen;
use boot_screen_proofs::display::tui::screen::load::named;
use boot_screen_proofs::display::version::version_label;

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-bootloader/src");

/// Every b"..." literal in `text`, outside line comments, with its line.
fn byte_strings(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let code = line.trim_start();
        if code.starts_with("//") || code.starts_with('*') || code.starts_with("/*") {
            continue;
        }
        let mut rest = line;
        while let Some(at) = rest.find("b\"") {
            let body = &rest[at + 2..];
            let end = body.find('"').unwrap_or(body.len());
            out.push((n + 1, body[..end].to_string()));
            rest = &body[(end + 1).min(body.len())..];
        }
    }
    out
}

fn has_apostrophe_s(s: &str) -> bool {
    let b = s.as_bytes();
    (1..b.len()).any(|i| {
        b[i - 1] == b'\''
            && b[i].eq_ignore_ascii_case(&b's')
            && b.get(i + 1).is_none_or(|c| !c.is_ascii_alphabetic())
    })
}

fn walk(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("the loader source") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            walk(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).expect("readable");
            for (n, s) in byte_strings(&text) {
                if has_apostrophe_s(&s) {
                    found.push(format!("{}:{n}: {s}", path.display()));
                }
            }
        }
    }
}

#[test]
fn no_string_the_loader_shows_has_an_apostrophe_s() {
    let mut found = Vec::new();
    walk(Path::new(SRC), &mut found);
    assert!(found.is_empty(), "apostrophe s in loader strings:\n{}", found.join("\n"));
}

#[test]
fn the_scan_finds_what_it_looks_for() {
    assert!(has_apostrophe_s("THE LOADER'S REASON"));
    assert!(has_apostrophe_s("the kernel's"));
    assert!(!has_apostrophe_s("the kernels"));
    assert_eq!(byte_strings("let a = b\"one\"; // b\"two\"\n// b\"three\"").len(), 2);
}

#[test]
fn the_screens_name_the_release_in_version() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../VERSION"));
    let want = format!("N\u{d8}NOS {} BETA", raw.expect("VERSION").trim());
    let label = version_label();
    let shown: String = label.as_bytes().iter().map(|&b| b as char).collect();
    assert_eq!(shown, want);
}

/// The ledger names each check the loader runs in words on the screen, its
/// serial name kept for the lines, and says the version against its floor
/// in words, every number it found still there.
#[test]
fn the_ledger_rows_read_in_words() {
    let rows: [(&[u8], &[u8]); 5] = [
        (b"MEASURE", b"Kernel hash"),
        (b"SIGNATURE", b"Signed with"),
        (b"ROLLBACK", b"Version"),
        (b"PROOF", b"Build proof"),
        (b"IMAGE", b"Kernel size"),
    ];
    for (serial, words) in rows {
        assert_eq!(named(serial), words, "{}", String::from_utf8_lossy(serial));
    }
    assert_eq!(version_seen(14, 14, false).as_bytes(), b"14, floor 14");
    assert_eq!(version_seen(13, 14, false).as_bytes(), b"13, under floor 14");
    assert_eq!(version_seen(15, 14, true).as_bytes(), b"15, floor 14, disk only");
}

/// Kernel setup names a way out every keyboard has: S saves and starts, Esc
/// starts without saving. F10, which many laptops send as a media key
/// without Fn, is never the only key named for leaving.
#[test]
fn kernel_setup_names_keys_every_keyboard_has() {
    use boot_screen_proofs::display::tui::screen::setup::{OPTIONS, READ};
    for strip in [&OPTIONS[..], &READ[..]] {
        let named = |key: &[u8], does: &[u8]| strip.iter().any(|&(k, d)| k == key && d == does);
        assert!(named(b"S", b"Save and start"), "no letter key saves");
        assert!(named(b"Esc", b"Start without saving"), "no Esc to leave");
        for (key, _) in strip {
            let f_key = key.len() > 1 && key[0] == b'F' && key[1..].iter().all(u8::is_ascii_digit);
            assert!(!f_key, "{} is named", String::from_utf8_lossy(key));
        }
    }
}
