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

//! Any words as the operands of sys_cap_grant, sys_cap_revoke and
//! MkCapCheck, and any register as a narrowed argument, through the kernel's
//! own rules mounted by path: a grant never gives a bit the caller lacks or
//! the target's envelope bars, only init revokes from a protected service,
//! and a register is never cut down to a field it does not fit.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/capability/check_gate.rs"]
mod check_gate;
#[path = "../../../../src/syscall/microkernel/capability/grant_rule.rs"]
mod grant_rule;
#[path = "../../../../src/syscall/microkernel/narrow.rs"]
mod narrow;

fn word(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(core::array::from_fn(|j| *b.get(i * 8 + j).unwrap_or(&0)))
}

fuzz_target!(|data: &[u8]| {
    let Some((&f, b)) = data.split_first() else { return };
    let (held, envelope, admin, mask) = (word(b, 0), word(b, 1), word(b, 2), word(b, 3));
    let caller = (f & 1 != 0).then_some(held);
    let target = (f & 2 != 0).then_some(envelope);
    if grant_rule::grant_decision(caller, target, admin, mask) {
        let (h, e) = (caller.unwrap(), target.unwrap());
        assert!(h & admin != 0, "a grant needs Admin");
        assert_eq!(mask & !h, 0, "a grant never gives a bit the caller lacks");
        assert_eq!(mask & !e, 0, "a grant never lifts a target above its envelope");
    }
    assert_eq!(grant_rule::may_revoke(held, admin), held & admin == admin);
    let [same, adm, init, parent, protected] = core::array::from_fn(|i| f >> (2 + i) & 1 != 0);
    let revoked = grant_rule::revoke_decision(same, adm, init, parent, protected);
    if revoked && !same {
        assert!(adm && (init || !protected && parent));
    }
    let facts = check_gate::Facts { same_group: same, heard_from: parent, unredacted: init };
    assert_eq!(check_gate::may_check(&facts), same || parent || init);
    let r = word(b, 4);
    assert_eq!(narrow::u32_arg(r).map(u64::from), (r <= u64::from(u32::MAX)).then_some(r));
    assert_eq!(narrow::u16_arg(r).map(u64::from), (r <= u64::from(u16::MAX)).then_some(r));
    assert_eq!(narrow::u8_arg(r).map(u64::from), (r <= u64::from(u8::MAX)).then_some(r));
});
