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

//! The refusal for every reason the advice tables name, and for one they do
//! not, at every mode: each draws its own words, and each says what to do.
//! That the words stay on the display and apart is held in
//! nonos-bootloader/boot_proofs.

use boot_screen_proofs::display::boot::refusal::{advice, paint, KERNEL, PLATFORM, POLICY};
use boot_screen_proofs::screen::shoot;

use crate::menu::changed;
use crate::modes::{MODES, PAD};
use crate::png::save;

fn reasons() -> Vec<&'static [u8]> {
    let mut all: Vec<&[u8]> =
        KERNEL.iter().chain(&PLATFORM).chain(&POLICY).map(|(r, _)| *r).collect();
    all.push(b"an unforeseen reason the tables do not name");
    all
}

fn name_of(reason: &[u8]) -> String {
    let s: String =
        reason.iter().map(|&b| if b.is_ascii_alphanumeric() { b as char } else { '_' }).collect();
    s.to_ascii_lowercase()
}

#[test]
fn every_refusal_draws_its_own_words_at_every_mode() {
    for (w, h) in MODES {
        let mut last = None;
        for reason in reasons() {
            let shot = shoot(w, h, PAD, || paint(reason));
            save(&format!("refusal_{}", name_of(reason)), &shot);
            if let Some(l) = &last {
                assert!(changed(l, &shot) > 0, "{w}x{h}: {} draws nothing new", name_of(reason));
            }
            last = Some(shot);
        }
    }
}

#[test]
fn every_refusal_says_what_happened_and_what_to_do() {
    for reason in reasons() {
        let a = advice(reason, false);
        for (part, text) in [("title", a.title), ("what", a.what), ("remedy", a.remedy)] {
            assert!(!text.is_empty(), "{}: no {part}", name_of(reason));
        }
        assert!(a.what.ends_with(b"."), "{}: what is not a sentence", name_of(reason));
        assert!(a.remedy.ends_with(b"."), "{}: remedy is not a sentence", name_of(reason));
    }
}

/// The reason each refusal site passes reaches the words written for it,
/// not those of a reason that starts the same way, nor the screen for a
/// reason no table names.
#[test]
fn each_refusal_site_reaches_its_own_words() {
    let sites: [(&[u8], &[u8]); 5] = [
        (b"Rollback: floor 15 above image index 14", b"This kernel is older than allowed"),
        (b"Rollback floor could not be raised to index 14", b"The TPM did not take this release"),
        (
            b"This CPU has no NX bit: NONOS keeps writable memory from running, and cannot here",
            b"This machine is not supported",
        ),
        (b"This CPU addresses under 36 bits of physical memory", b"This machine is not supported"),
        (b"kernel too small for measurement", b"The kernel is cut short"),
    ];
    for (reason, title) in sites {
        let said = advice(reason, false).title;
        assert_eq!(said, title, "{}", String::from_utf8_lossy(reason));
    }
}

/// Every reason the security policy refuses an entry for reaches the
/// screen and the words written for it: the policy shows the reason it
/// refused for (nonos-bootloader/src/boot/security/policy.rs), and each
/// reason it can give has advice of its own.
#[test]
fn each_policy_refusal_shows_its_own_reason() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-bootloader/src");
    let policy = std::fs::read_to_string(format!("{root}/boot/security/policy.rs")).unwrap();
    assert!(
        policy.contains("show_error_screen(enforcement.reason.as_bytes())"),
        "the policy refusal shows a fixed line, not the reason it refused for"
    );
    let mut reasons = Vec::new();
    let mut dirs = vec![std::path::PathBuf::from(format!("{root}/security/enforce"))];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                for piece in text.split("deny(\"").skip(1) {
                    reasons.push(piece[..piece.find('"').unwrap()].to_string());
                }
            }
        }
    }
    assert!(reasons.len() >= 9, "the policy gives {} reasons", reasons.len());
    let unknown = advice(b"an unforeseen reason the tables do not name", false).title;
    for reason in reasons {
        assert_ne!(advice(reason.as_bytes(), false).title, unknown, "{reason} has no advice");
    }
}
