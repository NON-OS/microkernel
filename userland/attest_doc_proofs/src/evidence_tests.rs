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

//! What leaves the window, the text for the clipboard and the code, and what
//! each page says about checking the same thing elsewhere.

use crate::boots::*;
use crate::proofs::evidence::{code, text};
use crate::proofs::judge::facts::*;
use crate::proofs::judge::guide::guide;
use crate::proofs::judge::signed::Signed;
use crate::proofs::judge::step::{Item, CHAIN};
use crate::proofs::judge::text::hex;

#[test]
fn the_text_carries_every_line_and_the_signed_bytes() {
    let b = judged(&good(), &signed());
    let t = text("0.9", &b, &signed());
    for s in b.steps() {
        assert!(t.contains(&s.reason), "{:?}", s.item);
        assert!(s.values.iter().all(|v| t.contains(&v.text)));
    }
    assert!(t.contains(&format!("2 [In the release] {} 0x19 vfs", hex(&[2; 32]))));
    assert!(t.contains("1 [In the kernel] none 0x7fff init"));
    assert!(t.contains("(TPMS_ATTEST): a1a1a1a1") && t.contains(&hex(&[0xC3; 64])));
    assert!(!text("0.9", &b, &Signed::Refused).contains("TPMS_ATTEST"));
}

#[test]
fn the_code_names_the_release_and_not_the_machine() {
    let t = code("0.9", &good()).unwrap();
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines[0], "NONOS 0.9");
    for (line, value) in lines[1..].iter().zip([KERNEL, KERNEL_ROOT, PROGRAM_ROOT, LOADER]) {
        assert!(line.ends_with(&hex(&value)), "{line}");
    }
    assert_eq!(lines.len(), 5);
    for own in [hex(&[0xC3; 64]), hex(&LIST), hex(&PCR9), hex(&[8; 32])] {
        assert!(!t.contains(&own), "a value of this machine is on the screen");
    }
}

#[test]
fn a_loader_nobody_measured_is_marked_and_a_missing_kernel_gives_no_code() {
    let own = Loader::SelfReported { measurement: LOADER, tree: tree([1; 32]) };
    let t = code("0.9", &Facts { loader: Some(own), ..good() }).unwrap();
    assert!(t.trim_end().ends_with(", not measured"));
    assert_eq!(code("0.9", &Facts { record: None, ..good() }), None);
    let zero = Record { kernel: [0; 32], ..RECORD };
    assert_eq!(code("0.9", &Facts { record: Some(zero), ..good() }), None);
}

#[test]
fn every_line_says_what_was_checked_against_what_and_how_to_settle_it() {
    let b = judged(&good(), &signed());
    let items: Vec<Item> = b.steps().map(|s| s.item).collect();
    assert_eq!(items[..CHAIN.len()], CHAIN);
    for item in items {
        for keys in [Keys::Unsaid, Keys::Release, Keys::Development] {
            let g = guide(item, keys);
            for said in [g.checked, g.against, g.limits] {
                assert!(said.ends_with('.'), "{item:?}: {said}");
            }
            let end = if g.command.is_some() { ':' } else { '.' };
            assert!(g.elsewhere.ends_with(end), "{item:?}: {}", g.elsewhere);
            let tools = ["nonos-proof-verify ", "b3sum ", "nsh --connect ", "caps"];
            assert!(g.command.is_none_or(|c| tools.iter().any(|t| c.starts_with(t))));
        }
    }
}
