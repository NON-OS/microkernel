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

//! The kept release roots pinned in the keyring source: the loop turns on
//! a bounded wait and asks the kernel once a turn, and only the shell
//! reaches the roots ops, checked first.

use nonos_lock::roots_wire::{OP_ROOTS_LOAD, OP_ROOTS_STATE};

#[test]
fn the_loop_turns_on_a_bounded_wait_and_asks_the_kernel_once_a_turn() {
    let runner = include_str!("../../capsule_keyring/src/server/runner.rs");
    assert!(runner.contains("const TURN_MS: u64 = 1_000;"));
    assert!(
        runner.contains("ipc_recv_from(0, &mut buf[..MAX_MSG], TURN_MS, &mut sender_pid, None);")
    );
    assert_eq!(runner.matches("crate::roots::tick(&mut roots);").count(), 1);
    let serve = include_str!("../../capsule_keyring/src/roots/serve.rs");
    assert_eq!(serve.matches("mk_read_kept_roots(").count(), 1, "more than one ask a turn");
    assert!(!serve.contains("ipc_call"), "the keyring waits on the shell");
}

#[test]
fn the_shell_check_is_the_first_statement_before_a_roots_op_is_read() {
    let d = include_str!("../../capsule_keyring/src/server/dispatch.rs");
    let branch = "if nonos_lock::roots_wire::OPS.contains(&req.op) {";
    let body = &d[d.find(branch).unwrap() + branch.len()..];
    let first = body.lines().map(str::trim).find(|l| !l.is_empty()).unwrap();
    assert_eq!(
        first,
        "if !crate::protocol::roots_may_ask(req.op, sender_pid, super::registry::owner_of) {"
    );
    let gate = body.find("roots_may_ask(").unwrap();
    assert!(gate < body.find("crate::roots::handle(roots, req)").unwrap());
    assert_eq!(d.matches("crate::roots::handle(").count(), 1, "a roots op served elsewhere");
    // Nothing before the branch answers a roots op: no retired or wallet op
    // shares its number.
    use crate::server::protocol::gated::WALLET_ONLY;
    use crate::server::protocol::retired::RETIRED;
    for op in [OP_ROOTS_LOAD, OP_ROOTS_STATE] {
        assert!(!WALLET_ONLY.contains(&op) && !RETIRED.contains(&op), "{op} answered first");
    }
}
