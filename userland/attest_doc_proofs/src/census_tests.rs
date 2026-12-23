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

//! Every process that holds a capability is either admitted by the spawn
//! gate or counted as something else, and none is counted twice.

use crate::proofs::census::marks::{AUTHORITY_PUBLISHER, CAP_NETWORK, STARTING_MS};
use crate::proofs::census::{census, is_thread, Admitted, Proc};

const RUNNING: u8 = 2;
const SLEEPING: u8 = 3;
const NEW: u8 = 0;
const ZOMBIE: u8 = 5;

fn p(pid: u32, state: u8, caps: u64, name: &'static [u8]) -> Proc<'static> {
    Proc { pid, state, uptime_ms: 60_000, caps, name }
}

fn a(pid: u32, caps: u64, authority: u8) -> Admitted {
    Admitted { pid, caps, authority }
}

#[test]
fn a_machine_where_every_holder_was_admitted_counts_clean() {
    let procs = [
        p(1, SLEEPING, 0x3FF, b"init"),
        p(2, RUNNING, 0x19, b"vfs"),
        p(3, SLEEPING, 0x1D, b"net.anon"),
        p(4, SLEEPING, 0, b"foreign:busybox"),
    ];
    let reg = [a(2, 0x19, 0), a(3, 0x1D, 0)];
    let c = census(&procs, &reg);
    assert_eq!((c.running, c.admitted, c.unadmitted), (4, 2, 0));
    assert_eq!((c.kernel, c.sandboxed, c.network), (1, 1, 1));
}

#[test]
fn a_process_holding_authority_with_no_record_is_counted_and_named() {
    let procs = [p(2, RUNNING, 0x19, b"vfs"), p(9, RUNNING, 0x4, b"rogue")];
    let c = census(&procs, &[a(2, 0x19, 0)]);
    assert_eq!(c.unadmitted, 1);
    assert_eq!(c.first_unadmitted, Some(9));
}

#[test]
fn a_capsule_mid_spawn_is_neither_passed_nor_failed() {
    let young =
        Proc { pid: 7, state: RUNNING, uptime_ms: STARTING_MS - 1, caps: 0x19, name: b"app" };
    let c = census(&[p(2, RUNNING, 0x19, b"vfs"), young], &[a(2, 0x19, 0)]);
    assert_eq!((c.starting, c.unadmitted), (1, 0));
    let old = Proc { uptime_ms: STARTING_MS, ..young };
    assert_eq!(census(&[old], &[]).unadmitted, 1);
}

#[test]
fn new_and_exited_processes_are_not_counted() {
    let procs = [p(5, NEW, 0x19, b"app"), p(6, ZOMBIE, 0x19, b"gone")];
    let c = census(&procs, &[]);
    assert_eq!(c.running, 0);
    assert_eq!(c.unadmitted, 0);
}

#[test]
fn only_init_by_name_is_the_kernels_own() {
    let c = census(&[p(1, RUNNING, 0x3FF, b"initx")], &[]);
    assert_eq!((c.kernel, c.unadmitted), (0, 1));
    let c = census(&[p(1, RUNNING, 0x3FF, b"init"), p(9, RUNNING, 0x3FF, b"init")], &[]);
    assert_eq!((c.kernel, c.unadmitted), (1, 1), "another program of that name");
}

#[test]
fn a_capsule_on_a_publisher_signature_alone_is_counted_apart() {
    let c = census(
        &[p(2, RUNNING, 0x19, b"vfs"), p(3, RUNNING, 0x19, b"app")],
        &[a(2, 0x19, 0), a(3, 0x19, AUTHORITY_PUBLISHER)],
    );
    assert_eq!((c.vendor, c.signed_only), (1, 1));
}

#[test]
fn roots_enrolled_on_this_machine_are_counted_apart() {
    let c = census(&[p(2, RUNNING, 0x19, b"tool")], &[a(2, 0x19, 7)]);
    assert_eq!(c.enrolled, 1);
}

#[test]
fn network_holders_are_counted_from_the_registry_mask() {
    let c = census(
        &[p(2, RUNNING, 0, b"a"), p(3, RUNNING, 0, b"b")],
        &[a(2, CAP_NETWORK | 0x18, 0), a(3, 0x18, 0)],
    );
    assert_eq!(c.network, 1);
}

#[test]
fn a_capability_gained_since_the_admission_is_counted_and_one_dropped_is_not() {
    let reg = [a(2, 0x19, 0), a(3, 0x1D, 0)];
    let c = census(&[p(2, RUNNING, 0x39, b"vfs"), p(3, RUNNING, 0x18, b"net")], &reg);
    assert_eq!(c.grown, 1);
}

#[test]
fn a_thread_is_no_program_and_a_row_that_holds_more_than_its_leader_is_one() {
    assert!(is_thread(90, 0x19, Some((7, 0x19))) && is_thread(90, 0x9, Some((7, 0x19))));
    assert!(!is_thread(90, 0x39, Some((7, 0x19))), "it holds what its leader does not");
    assert!(!is_thread(7, 0x19, Some((7, 0x19))), "the leader is the program");
    assert!(!is_thread(90, 0x19, None), "no leader in the table");
}
