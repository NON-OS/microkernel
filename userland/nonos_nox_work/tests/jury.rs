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

//! The jury calls and the seed plan, for fixed inputs, held equal to
//! tests/fixtures/jury_calls.txt and jury_plan.txt; nox/vyper/tests/
//! test_jury_calls.py holds the same files to the compiled ABI and to what
//! the real NoxJury and NoxTpmChallenge accept in each block.

mod host;

use host::Host;
use nonos_nox_work::jury_calls as c;
use nonos_nox_work::jury_plan::{audit_seed, draw_seed, Seed, EPOCH_BLOCKS, MARGIN, PROOF_BLOCKS};

const CALLS: &str = include_str!("fixtures/jury_calls.txt");
const PLAN: &str = include_str!("fixtures/jury_plan.txt");
const JURY: [u8; 32] = [0x77; 32];
const MACHINE: [u8; 32] = [0x44; 32];
/// A draw block well inside its epoch, and one 50 blocks before its end.
const D: u64 = 3 * EPOCH_BLOCKS + 100;
const LATE: u64 = 4 * EPOCH_BLOCKS - 50;
const AUDIT_EPOCH: u64 = 4 * EPOCH_BLOCKS;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn seed(s: Option<Seed>) -> String {
    match s {
        Some(Seed::Wait(h)) => format!("wait {h}"),
        Some(Seed::Header(n)) => format!("header {n}"),
        Some(Seed::Bare) => "bare".into(),
        None => "closed".into(),
    }
}

#[test]
fn every_jury_call_is_the_contracts() {
    let header: Vec<u8> = (0..70u8).collect();
    let salt = [0x66; 32];
    let commitment = c::vote_commit(&Host, &JURY, &MACHINE, 1, &salt);
    let lines = [
        ("draw", c::draw(&JURY, None)),
        ("draw_proved", c::draw(&JURY, Some(&header))),
        ("audit", c::audit(None)),
        ("audit_proved", c::audit(Some(&header))),
        ("vote_commit", commitment.to_vec()),
        ("commit_vote", c::commit_vote(&JURY, &MACHINE, &commitment)),
        ("reveal_vote", c::reveal_vote(&JURY, &MACHINE, 1, &salt)),
        ("resolve", c::resolve(&JURY)),
        ("finalize", c::finalize(&JURY)),
    ];
    let got: Vec<String> = lines.iter().map(|(n, b)| format!("{n} {}", hex(b))).collect();
    assert_eq!(got, CALLS.lines().collect::<Vec<_>>());
}

fn plan_lines() -> Vec<String> {
    let mut out = Vec::new();
    let edge = (PROOF_BLOCKS - MARGIN) as i64;
    const NEAR: [i64; 8] = [126, 127, 128, 200, 254, 255, 256, 300];
    for off in [-1i64, 0, 1, 5, edge - 2, edge - 1, edge].into_iter().chain(NEAR) {
        let head = (D as i64 + off) as u64;
        out.push(format!("draw {D} {head} {}", seed(Some(draw_seed(D, head)))));
    }
    for off in [0i64, 1, 48, 49, 50, 60] {
        let head = (LATE as i64 + off) as u64;
        out.push(format!("draw {LATE} {head} {}", seed(Some(draw_seed(LATE, head)))));
    }
    for off in [-1i64, 0, 1, 110, 111, 112, 127, 128, 129, 238, 239, 240, 300] {
        let head = (AUDIT_EPOCH as i64 + off) as u64;
        out.push(format!("audit {head} {}", seed(audit_seed(head))));
    }
    out
}

#[test]
fn the_plan_is_the_one_the_contracts_were_checked_on() {
    let got = plan_lines();
    if std::env::var_os("NONOS_WRITE_JURY_PLAN").is_some() {
        std::fs::write("tests/fixtures/jury_plan.txt", got.join("\n") + "\n").unwrap();
    }
    assert_eq!(got, PLAN.lines().collect::<Vec<_>>());
}

#[test]
fn a_draw_waits_proves_then_goes_bare_and_each_wait_ends() {
    let kinds: Vec<u8> = (D - 1..D + 400)
        .map(|head| match draw_seed(D, head) {
            Seed::Wait(h) => {
                assert!(h >= head && draw_seed(D, h) != Seed::Wait(h), "{head}");
                0
            }
            Seed::Header(n) => {
                assert_eq!(n, D);
                1
            }
            Seed::Bare => 2,
        })
        .collect();
    let mut runs = kinds.clone();
    runs.dedup();
    assert_eq!(runs, [0, 1, 0, 2], "wait, prove, wait out the margin, bare");
}
