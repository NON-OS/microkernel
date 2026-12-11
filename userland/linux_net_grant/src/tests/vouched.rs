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

//! A grant by policy: NET_ANON in a policy vouched as a local trailer and a
//! program proved in the same family, and nothing for bytes that are not a
//! policy or a blob measured another way.

use nonos_linux_policy::mask::{FILES_HOME, NET_ANON};
use nonos_linux_policy::vouch::vouched_hash;

use super::{family, policy, Kernel, PID, PROGRAM};
use crate::{by_policy, decide, Ask, Grant, Refusal};
use crate::{LOCAL, PUBLISHER};

#[test]
fn a_policy_with_net_anon_vouched_and_proved_in_the_family_is_granted() {
    let p = policy(NET_ANON | FILES_HOME);
    assert_eq!(by_policy(PID, &p, &family(&p)), Ok(Grant::Policy { program: PROGRAM }));
    assert_eq!(
        decide(PID, Ask::Policy(&p), &family(&p)),
        Ok((Grant::Policy { program: PROGRAM }, 5))
    );
}

#[test]
fn a_program_without_net_anon_gets_no_grant() {
    let p = policy(FILES_HOME);
    assert_eq!(by_policy(PID, &p, &family(&p)), Err(Refusal::NoNetAnon));
}

#[test]
fn a_family_whose_measurements_lack_the_policy_or_the_program_gets_no_grant() {
    let p = policy(NET_ANON);
    let k = Kernel::default();
    k.family(PID, 5, &[PROGRAM]);
    assert_eq!(by_policy(PID, &p, &k), Err(Refusal::PolicyNotVouched));
    let k = Kernel::default();
    k.family(PID, 5, &[vouched_hash(&p)]);
    assert_eq!(by_policy(PID, &p, &k), Err(Refusal::ProgramNotProved));
    let other = policy(NET_ANON | FILES_HOME);
    assert_eq!(
        by_policy(PID, &other, &family(&p)),
        Err(Refusal::PolicyNotVouched),
        "another policy"
    );
    assert_eq!(
        by_policy(PID + 1, &p, &family(&p)),
        Err(Refusal::PolicyNotVouched),
        "another family"
    );
    let k = family(&p);
    k.family(PID, 6, &[]);
    assert_eq!(by_policy(PID, &p, &k), Err(Refusal::PolicyNotVouched), "the next family");
}

/// A blob the kernel measured as a program (MkLocalVerify or
/// MkCapsuleVerify over its own bytes) that parses as a policy granting
/// NET_ANON and naming a program the family proved: measured under its plain
/// BLAKE3, never under the policy domain, so it vouches for nothing.
#[test]
fn a_program_shaped_attested_blob_that_parses_as_a_policy_is_refused() {
    let p = policy(NET_ANON | FILES_HOME);
    let k = Kernel::default();
    k.family(PID, 5, &[PROGRAM, *blake3::hash(&p).as_bytes()]);
    assert_eq!(by_policy(PID, &p, &k), Err(Refusal::PolicyNotVouched));
    assert_eq!(decide(PID, Ask::Policy(&p), &k), Err(Refusal::PolicyNotVouched));
    let k = Kernel::default();
    k.family(PID, 5, &[PROGRAM, *blake3::hash(&p).as_bytes(), vouched_hash(&p)]);
    assert_eq!(
        by_policy(PID, &p, &k),
        Ok(Grant::Policy { program: PROGRAM }),
        "vouched as a policy"
    );
}

/// The hash of the policy domain recorded under the chain of a publisher: a payload a
/// certified publisher signed that is exactly the domain and a policy, which
/// a compromised personality had the kernel verify. The kernel says it was
/// never a local trailer, so it vouches for nothing; the program may still be
//those of / a publisher.
#[test]
fn a_publisher_verified_blob_that_is_the_domain_and_a_policy_is_refused_as_a_policy() {
    let p = policy(NET_ANON | FILES_HOME);
    let k = Kernel::default();
    k.family_by(PID, 5, &[(PROGRAM, LOCAL), (vouched_hash(&p), PUBLISHER)]);
    assert_eq!(by_policy(PID, &p, &k), Err(Refusal::PolicyNotVouched));
    assert_eq!(decide(PID, Ask::Policy(&p), &k), Err(Refusal::PolicyNotVouched));
    let k = Kernel::default();
    k.family_by(PID, 5, &[(PROGRAM, PUBLISHER), (vouched_hash(&p), LOCAL)]);
    assert_eq!(
        by_policy(PID, &p, &k),
        Ok(Grant::Policy { program: PROGRAM }),
        "a publisher's program"
    );
    let k = Kernel::default();
    k.family_by(PID, 5, &[(PROGRAM, LOCAL), (vouched_hash(&p), PUBLISHER | LOCAL)]);
    assert_eq!(by_policy(PID, &p, &k), Ok(Grant::Policy { program: PROGRAM }), "vouched here too");
}

#[test]
fn bytes_that_are_not_a_policy_get_no_grant() {
    let p = policy(NET_ANON);
    let k = family(&p);
    assert_eq!(by_policy(PID, &p[..255], &k), Err(Refusal::NotAPolicy));
    let mut bad = p;
    bad[0] ^= 1;
    assert_eq!(by_policy(PID, &bad, &k), Err(Refusal::NotAPolicy));
}
