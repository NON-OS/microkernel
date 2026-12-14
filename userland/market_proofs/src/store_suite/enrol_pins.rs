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

//! The store makes the three enrol operations with the numbers and the
//! lengths the kernel reads, asks nothing for an answer about another
//! release, and withdraws an enrol on the strip before it asks another.

const CALL: &str = include_str!("../../../capsule_app_store/src/store/enrol_call.rs");
const OPS: &str = include_str!("../../../../src/syscall/microkernel/workbench_consent/ops.rs");
const SEALED: &str = include_str!("../../../../src/security/dev_roots/sealed_rule.rs");
const RULE: &str = include_str!("../../../../src/security/dev_roots/release_rule.rs");
const SEAL: &str = include_str!("../../../../src/security/dev_roots/sealed.rs");
const SEND: &str = include_str!("../../../capsule_app_store/src/store/release_send.rs");

#[test]
fn the_store_makes_the_enrol_operations_the_kernel_serves_it() {
    for (op, n) in [("ASK_ENROL", 10), ("APPLY_ENROL", 11), ("WITHDRAW_ENROL", 12)] {
        let line = format!("pub const {op}: u64 = {n};");
        assert!(CALL.contains(&line) && OPS.contains(&line), "{line}");
    }
    assert!(OPS.contains("ASK_ENROL | APPLY_ENROL | WITHDRAW_ENROL => \"app.store\","));
    assert!(SEALED.contains("pub const ENTRY_LEN: usize = 32 + 8 + 8 + 1 + APP_MAX;"));
    assert!(SEALED.contains("const HEAD: usize = 8 + 8 + 1;"));
    assert!(SEALED.contains("pub const BODY_LEN: usize = HEAD + MAX_RELEASE * ENTRY_LEN;"));
    assert!(SEAL.contains("pub const SEALED_LEN: usize = BODY_LEN + 32;"));
    assert!(RULE.contains("pub const MAX_RELEASE: usize = MAX_ROOTS - CONSOLE_RESERVED;"));
    for line in ["pub const APP_MAX: usize = 32;", "pub const MAX_ROOTS: usize = 16;"] {
        assert!(RULE.contains(line), "{line}");
    }
    assert!(RULE.contains("pub const CONSOLE_RESERVED: usize = 4;"));
    assert!(CALL.contains("pub const SEALED_LEN: usize = 17 + 12 * 81 + 32;"));
    assert!(
        CALL.contains("[ASK_ENROL, r, n, len, 0, 0]") && CALL.contains("record: &[u8; RECORD_LEN]")
    );
}

#[test]
fn an_answer_for_another_release_asks_nothing_and_a_new_ask_withdraws_the_old() {
    let other = SEND.find("Asked::Enrol(EnrolSaid::OtherRelease)").unwrap();
    let ask = SEND.find("enrol_call::ask(&e.record, &name)").unwrap();
    let withdraw = SEND.find("self.withdraw_enrol();").unwrap();
    assert!(other < withdraw && withdraw < ask);
    assert!(SEND.contains("filter(|l| bound(l, e))"));
    assert!(SEND.contains("Next::Enrolled => self.send_terminal(&name, start_release),"));
}
