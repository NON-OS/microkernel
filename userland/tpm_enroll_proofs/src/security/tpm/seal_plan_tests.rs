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

//! SEAL's decision (owner/seal.rs `plan`), every state of the four inputs:
//! a set lockout refuses first; the pair and consent gate both seals; and
//! only a whole seal, which needs the owner clear, changes the owner.

use super::owner::{plan, Plan, PlanRefusal};

#[test]
fn every_state_gets_the_plan_the_rules_give() {
    for bits in 0u8..16 {
        let (owner, lockout, pair, consent) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, bits & 8 != 0);
        let p = plan(owner, lockout, pair, consent);
        if lockout {
            assert_eq!(p, Plan::Refuse(PlanRefusal::AlreadySealed), "condition 3 first: {bits:04b}");
        }
        if p == Plan::FinishLockout {
            assert!(owner && !lockout && pair && consent, "{bits:04b}");
        }
        if p == Plan::Full {
            assert!(!owner && !lockout && pair && consent, "{bits:04b}");
        }
        if owner {
            assert_ne!(p, Plan::Full, "an owner already set is never sealed again: {bits:04b}");
        }
        if !lockout && pair && consent {
            assert!(matches!(p, Plan::Full | Plan::FinishLockout), "{bits:04b}");
        }
    }
    assert_eq!(plan(false, false, false, true), Plan::Refuse(PlanRefusal::PairNotOurs));
    assert_eq!(plan(false, false, true, false), Plan::Refuse(PlanRefusal::NoConsent));
    assert_eq!(plan(true, false, false, true), Plan::Refuse(PlanRefusal::PairNotOurs));
}
