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

//! The count of flagged records each syscall reads first
//! (adr/0006-clang-lld-image-bound-tool-children.md, the backstop): raised
//! before any flag, lowered once per record after it leaves the table, so
//! it returns to 0.

use super::super::local_build::{at, body};

const ENDING: &str = include_str!("../../../../../src/process/core/ending.rs");
const FINALIZE: &str = include_str!("../../../../../src/process/exit/finalize.rs");
const FLAGGED: &str = include_str!("../../../../../src/process/exit/ended_flagged.rs");
const ACCESS: &str = include_str!("../../../../../src/process/core/table/access.rs");

#[test]
fn the_count_is_raised_before_any_flag_and_lowered_at_the_finalize() {
    let f = body(ENDING, "pub(crate) fn flag_group(");
    let raised = at(f, "LIVE.fetch_add(1, Ordering::SeqCst);");
    assert!(raised < at(f, "PROCESS_TABLE.each("));
    assert!(
        at(f, "LIVE.fetch_add(flagged, Ordering::SeqCst);")
            < at(f, "LIVE.fetch_sub(1, Ordering::SeqCst);")
    );
    let new_flag = at(f, "if p.flags.fetch_or(ENDING, Ordering::AcqRel) & ENDING == 0 {");
    assert!(new_flag < at(f, "p.flags.fetch_or(COUNTED, Ordering::AcqRel);"));
    assert!(
        at(f, "p.flags.fetch_or(COUNTED, Ordering::AcqRel);") < at(f, "flagged.saturating_add(1)")
    );
    assert!(!f.contains("ENDING | COUNTED"));
    let gate = body(ENDING, "pub(crate) fn current_is_ending(");
    assert!(at(gate, "LIVE.load(Ordering::SeqCst) != 0") < at(gate, "current_process()"));
}

#[test]
fn a_flagged_record_leaves_the_count_after_its_removal_or_when_left_terminated() {
    let fin = body(FINALIZE, "pub(super) fn finalize_teardown(");
    assert!(at(fin, "terminate_process(pid)") < at(fin, "ending::forget(&pcb);"));
    let scan = body(FLAGGED, "pub(crate) fn end_flagged(");
    let left = at(scan, "if matches!(*pcb.state.lock(), ProcessState::Terminated(_)) {");
    assert!(at(scan, "end_record(") < left && left < at(scan, "forget(pcb);"));
}

#[test]
fn a_walk_holds_the_table_lock_an_insert_and_a_removal_take() {
    let each = body(ACCESS, "pub fn each(");
    assert!(each.contains("self.inner.read().iter().for_each("));
}

/// A record: flagged, counted, in the table.
type Rec = (bool, bool, bool);

/// Runs `ops` on two records: 0..2 flags record i if in the table, 2..4
/// forgets it as init does for one left Terminated, 4..6 removes and
/// forgets it as the finalize does. `again` sets COUNTED on every flag.
fn count_holds(ops: &[u8], again: bool) -> bool {
    let mut recs: [Rec; 2] = [(false, false, true); 2];
    let mut live: i64 = 0;
    for &op in ops {
        let r = &mut recs[usize::from(op % 2)];
        match op / 2 {
            0 if r.2 => {
                if !r.0 {
                    live += 1;
                }
                r.1 |= !r.0 || again;
                r.0 = true;
            }
            0 => {}
            1 => live -= i64::from(core::mem::take(&mut r.1)),
            _ => {
                r.2 = false;
                live -= i64::from(core::mem::take(&mut r.1));
            }
        }
        if live != recs.iter().filter(|r| r.1).count() as i64 {
            return false;
        }
    }
    true
}

fn every_run(again: bool) -> bool {
    (0..6u32.pow(5)).all(|n| {
        let ops: [u8; 5] = core::array::from_fn(|i| (n / 6u32.pow(i as u32) % 6) as u8);
        count_holds(&ops, again)
    })
}

#[test]
fn the_count_is_the_counted_records_in_every_order_of_flag_forget_and_removal() {
    assert!(every_run(false));
}

#[test]
fn a_flag_that_counts_a_forgotten_record_again_breaks_the_count() {
    assert!(!every_run(true));
}
