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

//! The juror step at each point of tests/fixtures/jury_step.txt, where
//! nox/vyper/tests/test_jury_step.py walks the real NoxJury through a draw,
//! commits, reveals, a resolve, a finalize, a reopen and a failure, and
//! holds the named step to what the jury takes in the next block.

use nonos_nox_work::jury_plan::Seed;
use nonos_nox_work::jury_step::{step, Step};
use nonos_nox_work::jury_view::{decision_read, first, panel_read, queued};

const STEPS: &str = include_str!("fixtures/jury_step.txt");

fn bytes(h: &str) -> Vec<u8> {
    (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap()).collect()
}

fn name(s: Step, margin: bool) -> &'static str {
    match s {
        Step::Draw(Seed::Header(_)) => "draw-header",
        Step::Draw(_) => "draw-bare",
        Step::Commit(_) => "commit",
        Step::Reveal(_) => "reveal",
        Step::Resolve => "resolve",
        Step::Finalize => "finalize",
        Step::WaitBlock(_) => "wait-block",
        Step::WaitTime(_) if margin => "wait-margin",
        Step::WaitTime(_) => "wait-time",
        Step::Behind => "behind",
        Step::Done => "done",
    }
}

#[test]
fn each_step_is_the_one_the_jury_takes() {
    let mut seen = std::collections::BTreeSet::new();
    for line in STEPS.lines() {
        let f: Vec<&str> = line.split(' ').collect();
        let (head, time) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let me: [u8; 32] = bytes(f[4]).try_into().unwrap();
        let p = panel_read(&bytes(f[5])).unwrap();
        let d = decision_read(&bytes(f[6])).unwrap();
        let s = step(&p, &d, f[1] == "1", &me, head, time);
        // A margin line is one where the jury still takes the commit or
        // reveal the step holds back.
        assert_eq!(name(s, f[0] == "wait-margin"), f[0], "{line:.40}");
        seen.insert(f[0]);
        match s {
            Step::Commit(i) | Step::Reveal(i) => assert_eq!(p.jurors[i], me),
            Step::WaitTime(t) => {
                assert!(t > time + 1);
                assert_ne!(step(&p, &d, true, &me, head, t - 1), s, "{line:.40}");
            }
            _ => {}
        }
    }
    assert_eq!(seen.len(), 11);
}

#[test]
fn a_short_or_out_of_range_answer_is_no_panel() {
    let line = STEPS.lines().nth(3).unwrap();
    let raw = bytes(line.split(' ').nth(5).unwrap());
    assert!(panel_read(&raw).is_some());
    assert!(panel_read(&raw[..32 * 27]).is_some(), "the exclusions are not read");
    assert!(panel_read(&raw[..32 * 26]).is_none());
    for (word, byte) in [(1 + 2, 30), (1 + 5, 23), (0, 23)] {
        let mut bad = raw.clone();
        bad[32 * word + byte] = 1;
        assert!(panel_read(&bad).is_none(), "word {word}");
    }
    let d = bytes(line.split(' ').nth(6).unwrap());
    assert_eq!(decision_read(&d).map(|d| d.state), Some(0));
    assert!(decision_read(&d[..32 * 7]).is_none());
}

#[test]
fn the_queue_names_the_first_panel() {
    let jury = [0x77; 32];
    assert!(first(&jury, &jury));
    assert!(!first(&[0; 32], &jury));
    assert_eq!(queued(3)[4..], [[0; 31].as_slice(), &[3]].concat());
}
