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

//! The claims this capsule tests against the live kernel.
//!
//! One read of the process table, not four, so the four verdicts describe the
//! same instant and cannot contradict each other because a capsule exited
//! between them.

use nonos_libc::mk_getpid;

use super::super::own_caps::declared;
use super::super::proofs::admitted_caps;
use super::held_by::{Rule, ADMIN, ADMIN_CLAIM, ADMIN_HOLDERS, LOG_CLAIM, OWN_CLAIM, RECORD_CLAIM};
use super::own_mask::own_mask_verdict;
use super::table::Tally;
use super::table_read::read;
use super::types::{Check, Verdict};

pub fn live() -> Option<[Check; 4]> {
    let me = mk_getpid();
    let t: Tally = read(me)?;
    Some([
        check(LOG_CLAIM, t.secret_loggers()),
        // The Admin holders are excluded by name and not by pid: the name is
        // what the manifest and the kernel agree on.
        check(ADMIN_CLAIM, t.beyond(ADMIN, ADMIN_HOLDERS)),
        // Without the registry this one is not settled.
        match admitted_caps() {
            Some(admitted) => check(RECORD_CLAIM, t.blank(&admitted)),
            None => rule(RECORD_CLAIM, Verdict::Unknown, 0),
        },
        rule(OWN_CLAIM, own_mask_verdict(me, t.own_mask), u32::from(!declared(t.own_mask))),
    ])
}

// `found` counts what the rule forbids, so zero passes for every rule.
fn check(of: Rule, found: u32) -> Check {
    rule(of, Verdict::from_bool(found == 0), found)
}

fn rule((claim, broken): Rule, verdict: Verdict, found: u32) -> Check {
    Check { claim, broken, verdict, found }
}
