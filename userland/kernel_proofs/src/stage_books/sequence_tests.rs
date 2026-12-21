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
//! Condition 6 and minor 10 of the hostile review: the steps of a staged
//! load run in the order of the checks page as the kernel runs them, the
//! very `sequence.rs` over a record of each call; a refusal at any step runs
//! no later step, and `finish` runs once on every return after the take.

use super::sequence_host::sequence::run;
use super::sequence_host::{Record, ORDER};

#[test]
fn a_staged_load_runs_every_step_of_the_checks_page_in_order() {
    let mut r = Record::default();
    assert_eq!(run(&mut r), Ok(42));
    assert_eq!(r.calls, ORDER);
}

#[test]
fn a_refusal_at_any_step_runs_no_later_step_and_finish_once_the_entry_is_taken() {
    for (i, &step) in ORDER.iter().enumerate().filter(|&(_, &s)| s != "finish") {
        let mut r = Record { refuse: Some(step), ..Record::default() };
        assert_eq!(run(&mut r), Err(-1), "{step}");
        let mut want = ORDER[..=i].to_vec();
        if i > 1 {
            want.push("finish");
        }
        assert_eq!(r.calls, want, "refused at {step}");
    }
}
