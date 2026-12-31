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

//! Every way a start ends before the program runs leaves a sentence the
//! person who typed it reads, naming the program (capsule_linux
//! start_words.rs): the markers each step logs, as the capsule writes them.

use crate::start_words::refused;

const PERL: &[u8] = b"/usr/bin/perl";

/// The markers of the steps that say only a marker, as the capsule has them.
const MARKERS: [&[u8]; 9] = [
    b"[LINUX] its home could not be opened\n",
    b"[LINUX] not an elf\n",
    b"[LINUX] image would not map\n",
    b"[LINUX] image would not copy\n",
    b"[LINUX] interpreter missing or broken\n",
    b"[LINUX] refused: nothing vouches for the interpreter\n",
    b"[LINUX] stack refused\n",
    b"[LINUX] start refused\n",
    b"[LINUX] a terminal program, and no Terminal took it\n",
];

#[test]
fn every_marker_only_step_names_the_program_and_why() {
    for m in MARKERS {
        let line = refused(PERL, m).expect("a sentence");
        assert!(line.starts_with("linux: /usr/bin/perl does not start: "), "{line}");
        assert!(line.ends_with('\n'));
        assert!(!line.contains("[LINUX]"), "words, not the marker: {line}");
    }
}

#[test]
fn the_home_step_says_its_home_folder() {
    assert_eq!(
        refused(PERL, b"[LINUX] its home could not be opened\n").as_deref(),
        Some("linux: /usr/bin/perl does not start: its home folder could not be made\n")
    );
}

#[test]
fn a_step_that_said_why_already_is_not_said_twice() {
    assert_eq!(refused(PERL, b"[LINUX] unproven program\n"), None);
    assert_eq!(refused(PERL, b"[LINUX] listed arguments refused\n"), None);
    assert_eq!(refused(PERL, b"[LINUX] not started in its image\n"), None);
}

#[test]
fn an_unknown_marker_still_reads_as_a_refusal() {
    assert_eq!(
        refused(PERL, b"[LINUX] something new\n").as_deref(),
        Some("linux: /usr/bin/perl does not start: it was refused (something new)\n")
    );
}

#[test]
fn every_marker_here_is_one_the_capsule_logs() {
    let src = [
        include_str!("../../../capsule_linux/src/linux/start_home.rs"),
        include_str!("../../../capsule_linux/src/linux/image/loaded.rs"),
        include_str!("../../../capsule_linux/src/linux/start_guest.rs"),
        include_str!("../../../capsule_linux/src/linux/terminal_hand.rs"),
    ]
    .concat();
    for m in MARKERS {
        let text = std::str::from_utf8(m).unwrap().replace('\n', "\\n");
        assert!(src.contains(&text), "{text}");
    }
}
