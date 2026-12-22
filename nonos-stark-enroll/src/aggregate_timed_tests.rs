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

//! The timed check the kernel runs before init (src/security/boot_aggregate/
//! timed.rs), on a real aggregate with a counting clock: passed with each
//! step timed, refused when the aggregate or its root is missing, and the
//! prover in the key of a kept proof.

use super::aggregate::check::BITS;
use super::aggregate::record::{encode, REFUSED, REFUSED_MISSING};
use super::aggregate::rule::{Refusal, Verdict};
use super::aggregate::timed::run_with;
use super::aggregate::{key, key_with, prover};
use super::aggregate_tests::{built, manifests, refs};

fn counting() -> impl FnMut() -> u64 {
    let mut t = 0;
    move || {
        t += 10;
        t
    }
}

#[test]
fn the_check_passes_the_aggregate_as_made_and_times_each_step() {
    let m = manifests();
    let b = built();
    let (v, t) = run_with(&refs(&m), Some(&b.blob), Some(b.root), &mut counting());
    assert_eq!(v, Verdict::Passed { count: m.len() as u16 });
    assert_eq!((t.measured, t.bits, t.measure_us, t.verify_us), (m.len() as u16, BITS, 10, 10));
}

#[test]
fn no_aggregate_or_no_root_is_refused_and_says_which() {
    let m = manifests();
    let mut calls = 0;
    let mut clock = || {
        calls += 1;
        0
    };
    let (v, t) = run_with(&refs(&m), None, None, &mut clock);
    assert_eq!(v, Verdict::Refused(Refusal::Missing));
    assert_eq!(calls, 0, "nothing is measured for a check that cannot run");
    assert_eq!(encode(Some(v), t)[1..3], [REFUSED, REFUSED_MISSING]);
    let b = built();
    let (v, _) = run_with(&refs(&m), Some(&b.blob), None, &mut counting());
    assert_eq!(v, Verdict::Refused(Refusal::Proof));
}

#[test]
fn a_kept_proof_answers_only_for_its_own_prover() {
    let m = manifests();
    assert_eq!(key(&refs(&m)), key_with(&refs(&m), &prover()));
    assert_ne!(prover(), [0xff; 32], "the tool reads its own bytes");
    let mut other = prover();
    other[0] ^= 1;
    assert_ne!(key(&refs(&m)), key_with(&refs(&m), &other));
}
