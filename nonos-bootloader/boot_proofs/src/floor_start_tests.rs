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

//! A floor on a boot path the release did not measure, by a start approval.

use crate::scripted_policy::{covering, raise, read, start, ELSEWHERE, HERE, WRITES};
use crate::scripted_tpm::Tpm;
use crate::security::tpm_nv::authorize::{authorized, Policy};
use crate::security::tpm_nv::pair::*;
use crate::security::tpm_nv::pair_cmd::{increment, write};
use crate::security::tpm_nv::pair_read::PairRead;
use crate::security::tpm_nv::start::start_policy;

/// Run `cmd` under any session the approvals give for `cc`.
fn forced(t: &mut Tpm, p: &Policy, cc: u32, written: bool, cmd: impl Fn(u32) -> Vec<u8>) -> bool {
    let mut submit = |c: &[u8], r: &mut [u8]| t.submit(c, r);
    let Some(session) = authorized(&mut submit, p, cc, written) else { return false };
    let mut out = [0u8; 512];
    submit(&cmd(session), &mut out).is_some() && out[6..10] == [0; 4]
}

/// The first eight bytes of each, as the release tool computes them
/// (tools/nonos_release_tests/test_floor_gate.py).
#[test]
fn the_start_policies_are_the_ones_the_release_tool_signs() {
    for (cc, first) in
        WRITES.into_iter().zip([0x0cdb3e65693b6a8a, 0xb7afecee9bf7bcbd, 0xdb98cee123fbe8ceu64])
    {
        let policy = start_policy(cc, cc == 0x138).unwrap();
        assert_eq!(policy[..8], first.to_be_bytes(), "{cc:#x}");
        assert_eq!(start_policy(cc, cc != 0x138), None, "{cc:#x} is not the first");
    }
}

#[test]
fn a_start_begins_the_floor_at_zero_on_any_path_and_locks_it() {
    let mut t = Tpm::new(ELSEWHERE);
    assert_eq!(read(&mut t, &start()), PairRead::Floor { floor: 0, set: true });
    assert_eq!(read(&mut t, &start()), PairRead::Floor { floor: 0, set: false });
    assert_ne!(t.nv[&BASE].attributes() & WRITELOCKED, 0);
    assert!(!raise(&mut t, &start(), 1), "a start raises nothing");
    assert!(!start().approvals.cover(&ELSEWHERE), "and the log says held, not raised");
}

#[test]
fn a_start_never_moves_a_floor_that_runs() {
    let mut t = Tpm::new(HERE);
    read(&mut t, &covering(HERE));
    assert!(raise(&mut t, &covering(HERE), 3));
    t.pcr4 = ELSEWHERE;
    // Another system asks for a session as if nothing were written yet.
    for written in [false, true] {
        assert!(!forced(&mut t, &start(), 0x134, written, |s| increment(COUNTER, s)));
        assert!(!forced(&mut t, &start(), 0x137, written, |s| write(BASE, 99, s)));
    }
    assert_eq!(read(&mut t, &start()), PairRead::Floor { floor: 3, set: false });
}

#[test]
fn another_system_that_starts_first_gives_no_lower_floor() {
    for (base, want) in [(1, PairRead::Floor { floor: 40, set: false }), (99, PairRead::Broken)] {
        let mut t = Tpm::new(ELSEWHERE);
        t.mute = vec![0x137];
        assert_eq!(read(&mut t, &start()), PairRead::Broken);
        t.mute.clear();
        assert!(forced(&mut t, &start(), 0x137, false, |s| write(BASE, base, s)));
        assert_eq!(read(&mut t, &start()), want, "base {base}");
    }
}

/// Every step of the first start and of a raise may be the last one before
/// the power goes: the next boot ends where this one would have.
#[test]
fn a_boot_cut_off_at_any_step_leaves_a_pair_the_next_one_finishes() {
    for (p, pcr4, to) in [(start(), ELSEWHERE, 0), (covering(HERE), HERE, 2)] {
        let mut steps = 0;
        loop {
            let mut t = Tpm::new(pcr4);
            t.left = Some(steps);
            read(&mut t, &p);
            raise(&mut t, &p, to);
            if t.left != Some(0) {
                break;
            }
            t.left = None;
            let PairRead::Floor { floor, .. } = read(&mut t, &p) else {
                panic!("cut after {steps} commands: no floor");
            };
            assert!(floor <= to && raise(&mut t, &p, to), "after {steps}");
            assert_eq!(read(&mut t, &p), PairRead::Floor { floor: to, set: false });
            steps += 1;
        }
        assert!(steps > 25, "the steps were counted: {steps}");
    }
}

#[test]
fn the_measured_path_needs_no_other_approval_and_sends_no_other_policy() {
    let mut t = Tpm::new(HERE);
    read(&mut t, &covering(HERE));
    assert!(raise(&mut t, &covering(HERE), 2));
    assert!(!t.sent.contains(&0x18F));
    let mut t = Tpm::new(ELSEWHERE);
    read(&mut t, &covering(HERE));
    assert!(!t.sent.contains(&0x18F) && !t.sent.contains(&0x134));
}
