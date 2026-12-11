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

//! Who may reach allowances, from the list of the keyring: only a wallet
//! sets one or reads the refusals, no one spends while nothing reserves a
//! forge name (not even the capsule that took `app.forge`), and no pid 0
//! reaches any of them.

use nonos_allowance::wire::{OP_ALLOW, OP_REFUSED, OP_REVOKE, OP_SPEND};

use crate::callers::allowance_may_ask;

const NAMES: [(&[u8], u32); 4] = [
    (b"app.nonos_wallet", 10),
    (b"app.nonos_wallet.2", 12),
    (b"app.forge", 20),
    (b"app.terminal", 30),
];

fn owner_of(name: &[u8]) -> Option<u32> {
    NAMES.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
}

#[test]
fn each_op_has_its_callers_and_no_others() {
    let may = |op, pid| allowance_may_ask(op, pid, owner_of);
    assert!(may(OP_ALLOW, 10) && may(OP_ALLOW, 12));
    assert!(may(OP_REVOKE, 10) && !may(OP_REVOKE, 20) && !may(OP_REVOKE, 30));
    assert!(!may(OP_ALLOW, 20) && !may(OP_ALLOW, 30));
    assert!(!may(OP_SPEND, 20), "app.forge is a name any capsule could take");
    assert!(!may(OP_SPEND, 10) && !may(OP_SPEND, 30));
    assert!(may(OP_REFUSED, 10) && !may(OP_REFUSED, 20) && !may(OP_REFUSED, 30));
    for op in [OP_ALLOW, OP_SPEND, OP_REFUSED, OP_REVOKE] {
        assert!(!allowance_may_ask(op, 0, |_| Some(0)), "pid 0 asks nothing");
    }
    assert!(!may(25, 10) && !may(54, 20));
}
