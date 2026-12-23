// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A pair somebody took apart with the empty owner password, on a real TPM 2.0
//! implementation: neither a deleted counter nor a base put back empty is
//! started again, by the measured path or by a start approval.

use super::floor_release::here;
use super::floor_start_release::start_only;
use super::swtpm::Swtpm;
use super::tools::{attempt, tool};
use crate::loader_floor::floor_seq::{floor_with, raise_with};
use crate::loader_floor::pair::{base_public, define, Pair, BOOT};
use crate::loader_floor::pair_read::{pair_read_with, PairRead};
use crate::loader_floor::policy_digest::auth_policy;

/// The pair of a machine whose floor shadow is above 0.
const KEPT: Pair = Pair { kept: true, ..BOOT };

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the swtpm of this test, over TCP.
    unsafe { crate::security::tpm::transact(cmd, out) }.ok()
}

#[test]
fn a_deleted_counter_is_not_started_above_every_release() {
    let Some(t) = Swtpm::start("a_deleted_counter_is_not_started_above_every_release") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 3));
    assert!(attempt(&t, "tpm2_nvundefine", &["0x01000022", "-C", "o"]), "with no password");
    for policy in [&p, &start_only()] {
        assert_eq!(pair_read_with(submit, policy, BOOT), PairRead::Broken);
        assert!(!raise_with(submit, policy, 4));
    }
    assert!(!attempt(&t, "tpm2_nvreadpublic", &["0x01000022"]), "not defined again");
    tool(Some(&t), "tpm2_clear", &["-c", "p"]);
    assert!(raise_with(submit, &here(&t), 3), "a clear is the way back");
    assert_eq!(floor_with(submit, &here(&t)), Some(3));
}

#[test]
fn a_base_put_back_empty_is_told_by_the_shadow() {
    let Some(t) = Swtpm::start("a_base_put_back_empty_is_told_by_the_shadow") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 3));
    assert!(attempt(&t, "tpm2_nvundefine", &["0x01000023", "-C", "o"]), "with no password");
    let empty = define(&base_public(&auth_policy(&p.key_name())));
    let mut out = [0u8; 4096];
    let n = submit(&empty, &mut out).expect("an answer");
    assert!(n >= 10 && out[6..10] == [0; 4], "defined again with no password");
    for policy in [&p, &start_only()] {
        assert_eq!(pair_read_with(submit, policy, KEPT), PairRead::BaseDeleted);
    }
    // What a machine without a shadow cannot tell: the floor begins again.
    assert_eq!(pair_read_with(submit, &p, BOOT), PairRead::Floor { floor: 0, set: true });
}
