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

//! Kernel setup through its source: the cursor never asks for a locked row,
//! and a refused step changes nothing. The source here is a stub for these
//! tests only; the loader plugs in the real model.

use super::mirror::{golden, Lines};
use crate::tui::setup::{Cursor, Done, Key, Kind, Row, Source};
use crate::tui::text;

/// A row: name, value index, values, lock.
type StubRow = (&'static [u8], usize, &'static [&'static [u8]], Option<&'static [u8]>);

struct Stub {
    rows: Vec<Vec<StubRow>>,
    kept: Vec<Vec<usize>>,
    steps: Vec<(usize, usize)>,
    refuse: bool,
}

const POLICY: &[&[u8]] = &[b"Standard", b"Hardened"];
const FLOOR: &[&[u8]] = &[b"Index 9"];
const NETWORK: &[&[u8]] = &[b"Off", b"On"];

fn stub() -> Stub {
    let rows = vec![
        vec![
            (&b"Security policy"[..], 0, POLICY, None),
            (b"Rollback floor", 0, FLOOR, Some(&b"release only"[..])),
        ],
        vec![(b"Network at start", 0, NETWORK, None)],
    ];
    let kept = rows.iter().map(|s| s.iter().map(|r| r.1).collect()).collect();
    Stub { rows, kept, steps: Vec::new(), refuse: false }
}

impl Source for Stub {
    fn sections(&self) -> usize {
        self.rows.len()
    }
    fn section(&self, s: usize) -> &[u8] {
        [&b"Security"[..], b"Privacy"][s]
    }
    fn rows(&self, s: usize) -> usize {
        self.rows[s].len()
    }
    fn row(&self, s: usize, r: usize) -> Row<'_> {
        let (name, v, values, lock) = self.rows[s][r];
        Row {
            name,
            value: values[v],
            help: b"What the loader insists on.",
            lock,
            kind: Kind::Option,
            changed: v != self.kept[s][r],
        }
    }
    fn step(&mut self, s: usize, r: usize, forward: bool) -> bool {
        self.steps.push((s, r));
        if self.refuse {
            return false;
        }
        let n = self.rows[s][r].2.len();
        let v = &mut self.rows[s][r].1;
        *v = if forward { (*v + 1) % n } else { (*v + n - 1) % n };
        true
    }
}

#[test]
fn a_locked_row_is_never_stepped() {
    let mut src = stub();
    let mut at = Cursor::default();
    assert_eq!(at.apply(&mut src, Key::Down), Done::Moved);
    for key in [Key::Left, Key::Right, Key::Right] {
        assert_eq!(at.apply(&mut src, key), Done::Locked);
    }
    assert!(src.steps.is_empty(), "the source was never asked");
}

#[test]
fn a_step_changes_the_row_and_counts_as_unsaved() {
    let mut src = stub();
    let mut at = Cursor::default();
    assert_eq!(at.apply(&mut src, Key::Right), Done::Stepped);
    assert_eq!(src.row(0, 0).value, b"Hardened");
    assert_eq!(Cursor::changes(&src), 1);
    assert_eq!(at.apply(&mut src, Key::Right), Done::Stepped);
    assert_eq!(Cursor::changes(&src), 0, "back to the kept value");
}

#[test]
fn a_refused_step_is_reported_and_changes_nothing() {
    let mut src = stub();
    src.refuse = true;
    let mut at = Cursor::default();
    assert_eq!(at.apply(&mut src, Key::Right), Done::Refused);
    assert_eq!(Cursor::changes(&src), 0);
}

#[test]
fn the_cursor_wraps_and_a_new_section_starts_at_its_top() {
    let mut src = stub();
    let mut at = Cursor::default();
    at.apply(&mut src, Key::Up);
    assert_eq!(at, Cursor { section: 0, row: 1 });
    at.apply(&mut src, Key::NextSection);
    assert_eq!(at, Cursor { section: 1, row: 0 });
    at.apply(&mut src, Key::NextSection);
    assert_eq!(at.section, 0);
    at.apply(&mut src, Key::PrevSection);
    assert_eq!(at.section, 1);
}

struct Empty;

impl Source for Empty {
    fn sections(&self) -> usize {
        0
    }
    fn section(&self, _: usize) -> &[u8] {
        b""
    }
    fn rows(&self, _: usize) -> usize {
        0
    }
    fn row(&self, _: usize, _: usize) -> Row<'_> {
        unreachable!("no rows")
    }
    fn step(&mut self, _: usize, _: usize, _: bool) -> bool {
        unreachable!("no rows")
    }
}

#[test]
fn a_source_with_nothing_does_nothing() {
    let mut at = Cursor::default();
    for key in [Key::Up, Key::Down, Key::Left, Key::Right, Key::NextSection] {
        assert_eq!(at.apply(&mut Empty, key), Done::Nothing);
    }
}

/// The value and the reason of the longest row stay apart and whole.
#[test]
fn a_long_value_and_its_reason_never_run_together() {
    const VALUES: &[&[u8]] = &[b"Ed25519, ML-DSA-65", b"The TPM refused what was saved here"];
    let why: &[u8] = b"Needs Secure Boot, a TPM and an IOMMU";
    for (v, said) in VALUES.iter().enumerate() {
        let mut src = stub();
        src.rows[0][1] = (b"Hardware random numbers", v, VALUES, Some(why));
        let mut out = Lines(Vec::new());
        text::setup(&mut out, &src, &Cursor::default());
        let all = out.0.join("\n");
        let locked = format!("locked: {}", String::from_utf8_lossy(why));
        assert!(all.contains(&locked), "{all}");
        assert!(!all.contains(&format!("{}locked", String::from_utf8_lossy(said))), "{all}");
        assert!(out.0.iter().all(|l| l.chars().count() <= text::WIDTH), "{all}");
    }
}

#[test]
fn setup_on_the_serial_console() {
    let mut src = stub();
    let mut at = Cursor::default();
    at.apply(&mut src, Key::Right);
    let mut out = Lines(Vec::new());
    text::setup(&mut out, &src, &at);
    golden("setup", &out);
}
