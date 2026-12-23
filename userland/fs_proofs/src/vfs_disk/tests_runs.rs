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

//! A run of keeps, replacements and removals, cut anywhere in it. The next
//! boot finds the store as one of the steps of the run left it, never a mix
//! of two, and a later cut never finds an earlier step than a cut before it.

use std::collections::BTreeSet;

use nonos_libc::disk;

use super::blk::error::BlkError;
use super::blk::store_remove::remove;
use super::blk::store_write::append;
use super::fixture::{bytes, image, install, refs, three, Layout};
use super::landing::every_landing;
use super::run::{digests, load_counting};

type Seen = BTreeSet<(String, usize, [u8; 16])>;

enum Op {
    Keep(&'static str, Vec<u8>),
    Drop(&'static str),
}

fn run() -> Vec<Op> {
    vec![
        Op::Keep("/kept/a", bytes(1, 500)),
        Op::Keep("/kept/b", bytes(2, 9000)),
        Op::Keep("/kept/a", bytes(3, 500)),
        Op::Drop("/kept/b"),
        Op::Keep("/kept/c", bytes(4, 300)),
        Op::Keep("/kept/b", bytes(5, 1200)),
        Op::Drop("/nonos/empty"),
        Op::Drop("/kept/a"),
        Op::Keep("/kept/d", bytes(6, 4000)),
    ]
}

fn apply(op: &Op) -> Result<(), BlkError> {
    match op {
        Op::Keep(name, data) => append(name, data),
        Op::Drop(name) => remove(name),
    }
}

fn seen() -> (Seen, usize) {
    let (files, refused) = load_counting().expect("the store still loads");
    (digests(&files).into_iter().collect(), refused)
}

/// The store after each step of the run, uncut, from `start`; and whether
/// that step was a removal, whose dropped descriptor a cut may leave
/// reading as damage (tests_remove.rs).
fn steps(start: &[u8]) -> Vec<(Seen, bool)> {
    install(start);
    let mut out = vec![(seen().0, false)];
    for op in run() {
        assert_eq!(apply(&op), Ok(()));
        let (now, refused) = seen();
        assert_eq!(refused, 0);
        out.push((now, matches!(op, Op::Drop(_))));
    }
    out
}

/// The step a boot that found `got` stands at, or why it stands at none.
fn step_of(steps: &[(Seen, bool)], got: &Seen, refused: usize) -> Result<usize, String> {
    let found = steps.iter().position(|(s, removal)| match refused {
        0 => s == got,
        1 => *removal && s == got,
        _ => false,
    });
    found.ok_or_else(|| format!("{refused} left out, found {got:?}"))
}

#[test]
fn a_run_cut_at_any_sector_loads_as_one_step_of_it_and_never_goes_back() {
    for layout in [Layout::Installer, Layout::Packer] {
        let start = image(&refs(&three()), layout);
        let steps = steps(&start);
        let sectors = disk::landed();
        let mut last = 0;
        for cut in 0..=sectors {
            install(&start);
            disk::power_fails_after(cut);
            for op in run() {
                let _ = apply(&op);
            }
            disk::power_on();
            let (got, refused) = seen();
            let at = step_of(&steps, &got, refused)
                .unwrap_or_else(|why| panic!("{layout:?} cut at {cut}: {why}"));
            assert!(at >= last, "{layout:?} cut at {cut}: back from step {last} to {at}");
            last = at;
        }
        assert_eq!(last, steps.len() - 1, "{layout:?}: the uncut run ends at its last step");
    }
}

#[test]
fn a_run_landing_any_part_of_the_cache_loads_as_one_step_of_it() {
    let start = image(&refs(&three()), Layout::Packer);
    let steps = steps(&start);
    install(&start);
    let whole = || {
        for op in run() {
            let _ = apply(&op);
        }
    };
    every_landing(&whole, &|g, landed, got| {
        let (got, refused) = got.expect("the store still loads");
        let got: Seen = got.into_iter().collect();
        if let Err(why) = step_of(&steps, &got, refused) {
            panic!("group {g} {landed:?}: {why}");
        }
    });
}
