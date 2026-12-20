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

//! The power-cut proofs. Three workloads of 200 calls each, cut at every
//! request each sent, with three draws of which cached sectors reached the
//! platter at each point: more than 10,000 cuts, each mounted and judged.

use super::judge::judge;
use super::run::{run, Run};
use super::volume::one_at_a_time;
use crate::disk::{Cut, Event};

const WORKLOADS: [u64; 3] = [0xC0FFEE, 0x5EED_0002, 0x5EED_0003];
const CALLS: usize = 200;
const DRAWS: u64 = 3;

fn cuts(run: &Run, workload: u64, torn: bool) -> (usize, Vec<String>) {
    let mut count = 0;
    let mut failed = Vec::new();
    for at in 0..=run.events.len() {
        for draw in 0..DRAWS {
            let seed = workload ^ ((at as u64) << 8) ^ draw;
            count += 1;
            if let Err(e) = judge(run, Cut { at, seed, torn }) {
                failed.push(e);
            }
        }
    }
    (count, failed)
}

pub(super) fn every(torn: bool) -> (usize, Vec<String>) {
    let mut count = 0;
    let mut failed = Vec::new();
    for w in WORKLOADS {
        let r = run(w, CALLS);
        let (c, f) = cuts(&r, w, torn);
        count += c;
        failed.extend(f);
    }
    (count, failed)
}

#[test]
fn ten_thousand_cuts_each_mount_a_tree_the_calls_passed_through() {
    let _one = one_at_a_time();
    let (count, failed) = every(false);
    println!("{count} cuts, {} failed", failed.len());
    assert!(count >= 10_000, "only {count} cuts");
    assert!(
        failed.is_empty(),
        "{} of {count} cuts failed; first: {:#?}",
        failed.len(),
        &failed[..failed.len().min(5)]
    );
}

#[test]
fn every_call_that_returns_has_flushed_what_it_sent() {
    let _one = one_at_a_time();
    for w in WORKLOADS {
        let r = run(w, CALLS);
        assert!(r.left_held.is_empty(), "calls returned with sectors held: {:?}", r.left_held);
        for (i, &(start, end)) in r.spans.iter().enumerate() {
            if start < end {
                assert!(matches!(r.events[end - 1], Event::Flush), "call {i} ended unflushed");
            }
        }
        assert!(
            r.reclaims > 0,
            "workload {w:#x} never reclaimed; the volume is too large to test reuse"
        );
    }
}
