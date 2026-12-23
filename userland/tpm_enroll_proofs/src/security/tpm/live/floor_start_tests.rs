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

//! A start approval on a real TPM 2.0 implementation, its policies as the
//! release tool computes them: the pair begins at 0 on a boot path no
//! approval names, and the approval then moves nothing.

use super::floor_release::here;
use super::floor_start_release::start_only;
use super::swtpm::Swtpm;
use super::tools::tool;
use crate::loader_floor::authorize::{authorized, Policy};
use crate::loader_floor::floor_cmd::succeeded;
use crate::loader_floor::floor_seq::raise_with;
use crate::loader_floor::pair::{BASE, BOOT, COUNTER};
use crate::loader_floor::pair_cmd::{increment, write, write_lock};
use crate::loader_floor::pair_read::{pair_read_with, PairRead};

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the swtpm of this test, over TCP.
    unsafe { crate::security::tpm::transact(cmd, out) }.ok()
}

/// A command under whatever session the approvals give, for an index said to
/// be `written` or not.
fn forced(p: &Policy, cc: u32, written: bool, cmd: impl Fn(u32) -> Vec<u8>) -> bool {
    let mut out = [0u8; 4096];
    authorized(&mut submit, p, cc, written)
        .and_then(|session| submit(&cmd(session), &mut out))
        .is_some_and(|n| succeeded(&out, n))
}

fn nothing_moves(p: &Policy) {
    for written in [false, true] {
        assert!(!forced(p, 0x134, written, |s| increment(COUNTER, s)), "raised, {written}");
        assert!(!forced(p, 0x137, written, |s| write(BASE, 1, s)), "rewritten, {written}");
        // A second lock of the base is taken and changes nothing.
        assert!(!forced(p, 0x138, written, |s| write_lock(COUNTER, s)), "locked, {written}");
    }
}

#[test]
fn a_start_begins_the_pair_once_and_moves_it_never() {
    let Some(_t) = Swtpm::start("a_start_begins_the_pair_once_and_moves_it_never") else {
        return;
    };
    let p = start_only();
    assert_eq!(pair_read_with(submit, &p, BOOT), PairRead::Floor { floor: 0, set: true });
    nothing_moves(&p);
    assert!(!raise_with(submit, &p, 1));
    assert_eq!(pair_read_with(submit, &p, BOOT), PairRead::Floor { floor: 0, set: false });
}

#[test]
fn a_start_moves_no_floor_another_release_raised() {
    let Some(t) = Swtpm::start("a_start_moves_no_floor_another_release_raised") else {
        return;
    };
    assert!(raise_with(submit, &here(&t), 3));
    nothing_moves(&start_only());
    let four = "0404040404040404040404040404040404040404040404040404040404040404";
    tool(Some(&t), "tpm2_pcrextend", &[&format!("4:sha256={four}")]);
    assert_eq!(
        pair_read_with(submit, &start_only(), BOOT),
        PairRead::Floor { floor: 3, set: false }
    );
}
