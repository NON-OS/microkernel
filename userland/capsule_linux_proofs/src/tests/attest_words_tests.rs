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

//! Each way a program's proof is refused before it runs has a sentence of
//! its own, naming the file that was missing or who refused it, so the
//! Terminal tells which (capsule_linux attest_words.rs).

use crate::attest_words::{kernel_refused, A_DOMAIN, NO_CERT, NO_MANIFEST, NO_TRAILER};

/// The errnos the kernel's proof check answers with (capsule_verify).
const ERRNOS: [i64; 5] = [-13, -22, -12, -27, -14];

fn all() -> Vec<&'static str> {
    let mut v = vec![NO_TRAILER, NO_MANIFEST, NO_CERT, A_DOMAIN];
    v.extend(ERRNOS.iter().map(|&e| kernel_refused(e)));
    v.push(kernel_refused(-1));
    v
}

#[test]
fn no_two_refusals_read_alike() {
    let words = all();
    let mut seen = std::collections::BTreeSet::new();
    for w in &words {
        assert!(seen.insert(*w), "said twice: {w}");
    }
}

#[test]
fn a_missing_file_is_named() {
    assert!(NO_TRAILER.contains(".zk_trailer.bin"));
    assert!(NO_MANIFEST.contains(".manifest.bin"));
    assert!(NO_CERT.contains(".nonos_id_cert.bin"));
}

#[test]
fn every_errno_of_the_kernel_has_its_own_words() {
    for e in ERRNOS {
        assert_ne!(kernel_refused(e), kernel_refused(-1), "errno {e}");
    }
}

#[test]
fn none_reads_as_a_log_marker() {
    for w in all() {
        assert!(!w.contains("[LINUX]") && !w.ends_with('\n'), "{w}");
    }
}

#[test]
fn the_proof_step_gives_these_words_and_no_other() {
    let src = [
        include_str!("../../../capsule_linux/src/linux/attest.rs"),
        include_str!("../../../capsule_linux/src/linux/attest_publisher.rs"),
    ]
    .concat();
    for old in
        ["no proof beside the program", "rejected by verification", "verification could not run"]
    {
        assert!(!src.contains(old), "{old}");
    }
}

#[test]
fn each_refusal_is_given_where_its_step_refuses() {
    let attest = include_str!("../../../capsule_linux/src/linux/attest.rs");
    let publisher = include_str!("../../../capsule_linux/src/linux/attest_publisher.rs");
    for (step, words) in [
        ("fetch(path, b\".zk_trailer.bin\")", "words::NO_TRAILER"),
        ("fetch(path, b\".manifest.bin\")", "words::NO_MANIFEST"),
        ("attest_local::verify(image, &trailer)", "words::NO_CERT"),
    ] {
        let at = attest.find(step).unwrap_or_else(|| panic!("{step} is gone"));
        let line_end = attest[at..].find(";\n").map_or(attest.len(), |n| at + n);
        assert!(attest[at..line_end].contains(words), "{step} does not give {words}");
    }
    assert!(publisher.contains("Err(super::attest_words::A_DOMAIN)"));
    assert!(publisher.contains("errno => Err(super::attest_words::kernel_refused(errno))"));
}
