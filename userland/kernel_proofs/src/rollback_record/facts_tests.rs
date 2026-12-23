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

//! MkBootFacts: the agreed 32-byte layout, filled from the rollback record,
//! zero where there is none, and the call that hands it out.

use super::facts_record::{encode, FACTS_LEN, FACTS_VERSION};
use super::rollback_rule::{RollbackFacts, RollbackRefusal};

const CALL: &str = include_str!("../../../../src/syscall/microkernel/boot_facts.rs");
const CAPS: &str = include_str!("../../../../src/syscall/contract/cap_table/mk.rs");

fn facts() -> RollbackFacts {
    RollbackFacts { index: 0x1122_3344_5566_7788, floor: 0x0A0B, state: 2, scheme: 3, key_class: 2 }
}

#[test]
fn the_record_has_the_agreed_layout() {
    let r = encode(Some(Ok(facts())), true, 6);
    assert_eq!((FACTS_LEN, FACTS_VERSION), (32, 1));
    assert_eq!(&r[0..2], &1u16.to_le_bytes(), "version");
    assert_eq!(&r[2..4], &32u16.to_le_bytes(), "length");
    assert_eq!((r[4], r[5], r[6], r[7]), (2, 3, 1, 6), "state, scheme, complete, reason");
    assert_eq!(&r[8..16], &0x1122_3344_5566_7788u64.to_le_bytes(), "index");
    assert_eq!(&r[16..24], &0x0A0Bu64.to_le_bytes(), "floor");
    assert_eq!(r[24], 2, "key class");
    assert_eq!(r[25], 2, "record accepted");
    assert_eq!(&r[26..], &[0; 6], "reserved");
}

#[test]
fn no_record_or_a_refused_one_says_so_beside_zero_fields() {
    let r = encode(None, false, 0);
    assert_eq!(&r[0..4], &[1, 0, 32, 0]);
    assert!(r[4..].iter().all(|&b| b == 0));
    assert_eq!(r[25], 0, "absent: never mistaken for unprotected");
    let r = encode(Some(Err(RollbackRefusal::Version)), false, 0);
    assert_eq!(r[25], 1, "refused");
    assert!(r[4..25].iter().all(|&b| b == 0) && r[26..].iter().all(|&b| b == 0));
    let unprotected = RollbackFacts { state: 0, ..facts() };
    let r = encode(Some(Ok(unprotected)), false, 0);
    assert_eq!((r[4], r[25]), (0, 2), "an unprotected boot that said so");
    let r = encode(None, true, 1);
    assert_eq!((r[6], r[7]), (1, 1), "the kernel's own facts stand without a record");
}

#[test]
fn the_call_answers_only_an_exact_buffer_with_the_live_facts() {
    let text: String = CALL.chars().filter(|c| !c.is_whitespace()).collect();
    for needle in [
        "ifout_len!=FACTS_LENasu64{returnERRNO_INVAL;}",
        "letrollback=crate::boot::handoff::api::rollback_facts();",
        "encode(rollback,registry_complete(),reason::last())",
        "write_user_bytes(out_ptr,&record).is_err(){returnERRNO_FAULT;}",
        "FACTS_LENasi64",
    ] {
        assert!(text.contains(needle), "{needle}");
    }
}

#[test]
fn only_an_attest_read_holder_may_ask() {
    let text: String = CAPS.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(text.contains("|SyscallNumber::MkBootFacts=>caps.can_attest_read(),"));
    assert_eq!(text.matches("MkBootFacts").count(), 1);
}
