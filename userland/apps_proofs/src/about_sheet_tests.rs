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

//! The sections beside Proofs: every line says what was read, a pass is only
//! an admission that was one, and what the window holds beyond its own word
//! is a problem.

use crate::about::section::{Section, SECTIONS};
use crate::about::sheet::Kind::{Pass, Problem, Text, Value};
use crate::about::sheet::{open, window, Kind, Row, Sheet};
use crate::about_data::admission::Admission;
use crate::about_data::caps::{ADMIN, ALL_CAPS, DEBUG, MASK};

fn rows(sheet: &Sheet) -> impl Iterator<Item = &Row> {
    sheet.groups.iter().flat_map(|g| &g.rows)
}

fn found<'a>(sheet: &'a Sheet, label: &str) -> (&'a str, Kind) {
    let r = rows(sheet).find(|r| r.label == label).expect(label);
    (&r.value, r.kind)
}

fn section(s: Section) -> Sheet {
    let mut state = crate::about_nav_tests::window();
    state.select(s);
    open(&state).expect("a section of lines")
}

#[test]
fn every_section_but_the_proofs_is_lines_with_no_empty_one() {
    for s in SECTIONS {
        let mut state = crate::about_nav_tests::window();
        state.select(s);
        let Some(sheet) = open(&state) else {
            assert!(s == Section::Proofs);
            continue;
        };
        assert!(rows(&sheet).all(|r| !r.label.is_empty() && !r.value.is_empty()));
    }
}

#[test]
fn only_an_admission_that_is_a_pass_is_drawn_as_one() {
    use Admission::{Enrolled, Missing, Proved, SignedOnly, Unbacked, Unread};
    for a in [Proved, Enrolled, Unbacked, SignedOnly, Missing, Unread] {
        let sheet = window(a, Some(MASK));
        let passes = rows(&sheet).filter(|r| r.kind == Pass).count();
        assert_eq!(passes, usize::from(a == Proved), "{a:?}");
    }
    assert_eq!(found(&window(Missing, None), "Admission"), ("Not admitted", Problem));
}

#[test]
fn a_kernel_that_is_not_proven_takes_the_pass_away() {
    let mut state = crate::about_nav_tests::window();
    state.select(Section::Window);
    state.proofs.board = None;
    assert_eq!(found(&open(&state).expect("lines"), "Admission"), ("Not proven", Text));
}

#[test]
fn a_bit_beyond_the_declared_ones_is_a_problem() {
    let own = window(Admission::Proved, Some(MASK));
    assert!(rows(&own).all(|r| r.kind != Problem));
    assert_eq!(found(&own, "Not granted").0, format!("16 of {}", ALL_CAPS.len()));
    let more = window(Admission::Proved, Some(MASK | ADMIN | 1 << 40));
    assert_eq!(found(&more, "Admin"), ("Held, and never asked for", Problem));
    assert_eq!(found(&more, "Not named here"), ("1 more", Problem));
    let logs = window(Admission::Proved, Some(MASK | DEBUG));
    assert_eq!(found(&logs, "Debug").1, Text, "the manifest offers it to a development image");
    let unread = window(Admission::Proved, None);
    assert_eq!(found(&unread, "Capabilities"), ("Not readable", Text));
}

#[test]
fn the_system_says_the_readings_in_words_and_marks_what_is_missing() {
    let system = section(Section::System);
    assert_eq!(found(&system, "On for"), ("1 d 2 h 3 min", Text));
    assert_eq!(found(&system, "Memory in use"), ("1.0 GiB of 8.0 GiB", Value));
    assert_eq!(found(&system, "Load over 1, 5 and 15 minutes").0, "0.25  0.25  0.25");
    assert_eq!(found(&system, "Power").0, "57%, charging, on mains");
    assert_eq!(found(&system, "Display").0, "2560 x 1440");
    assert_eq!(found(&system, "Touchpad"), ("Missing: no driver bound", Problem));
    assert_eq!(found(&system, "Keyboard").1, Text);
}

#[test]
fn a_boot_whose_disk_is_gone_says_so_under_system() {
    use crate::about::data::dma_words::no_disk;
    let mut state = crate::about_nav_tests::window();
    state.select(Section::System);
    assert!(rows(&open(&state).expect("lines")).all(|r| r.label != "Boot disk"));
    assert_eq!(no_disk(false), None);
    state.disk_warning = no_disk(true);
    let sheet = open(&state).expect("lines");
    assert_eq!(found(&sheet, "Boot disk"), ("Not found where the loader read it", Problem));
}

#[test]
fn a_boot_without_dma_protection_says_so_under_system() {
    let mut state = crate::about_nav_tests::window();
    state.select(Section::System);
    state.dma_warning = Some(b"No DMA protection");
    let sheet = open(&state).expect("lines");
    assert_eq!(found(&sheet, "Device memory"), ("No DMA protection", Problem));
    state.dma_warning = None;
    assert!(rows(&open(&state).expect("lines")).all(|r| r.label != "Device memory"));
}

#[test]
fn the_system_says_whether_every_program_was_proved_at_boot() {
    use crate::about::data::aggregate_words::aggregate;
    use crate::about::data::machine::Aggregate::{NotBuiltIn, NotYet, Proved, Refused};
    let system = section(Section::System);
    let (said, kind) = found(&system, "Programs proved at boot");
    assert_eq!((said, kind), (aggregate(Some(Proved { release_root: false })).0, Text));
    assert!(said.contains("development root"));
    let release = aggregate(Some(Proved { release_root: true }));
    assert!(release.0.contains("signed release root") && !release.1);
    // The image of make image: no check built in, said, and marked to look at.
    let own = aggregate(Some(NotBuiltIn));
    assert!(own.0.starts_with("Not checked: this kernel is not a release") && own.1, "{own:?}");
    assert!(own.0.contains("each program is still checked when it starts"));
    for other in [Some(NotYet), Some(Refused(2)), None] {
        let (words, look) = aggregate(other);
        assert!(look && !words.contains("proved"), "{other:?}: {words}");
    }
}
