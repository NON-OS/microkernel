# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A release claim whose jury failed can be challenged again (review R2),
on the deployed bond, jury and registry. The jury id is taken from its
subject, so a registry that opened every jury of a claim on the claim id
could open only one: after a failed jury the claim reopened but every
later challenge was refused, and a release could be made unchallengeable
by failing its first jury. Each challenge now opens its own jury, one at
a time. Here nine machines attest the release, which leaves one machine
for a jury that excludes them: every draw fails."""

import boa
from eth_abi import encode
from eth_hash.auto import keccak

from bond_kit import MIN_BOND
from jury_kit import mine_with_hashes
from test_nox_deploy import DAY, FEE, JN, STAKE, deploy, feed, op, starve
from mix_kit import draw as mix_draw

ZERO = b"\x00" * 32


def attested():
    k = deploy(JN)
    mids = [k.register(i, 10 * MIN_BOND, anchor=ZERO) for i in range(JN)]
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        k.b.warm(m)
    release = k.release_of(b"\x22" * 32)
    with boa.env.prank(op(k, JN - 1)):
        anchor = k.reg.publish(b"\x51" * 32, b"\x52" * 32, release)
    for i in range(9):
        with boa.env.prank(op(k, i)):
            k.reg.attest(anchor, mids[i], release)
    boa.env.time_travel(seconds=7 * DAY + 1)
    return k, mids, anchor, release


def test_a_claim_whose_jury_failed_is_challenged_again_one_jury_at_a_time():
    k, mids, anchor, release = attested()
    cid = keccak(encode(["bytes32", "bytes32"], [anchor, release]))
    challenger = boa.env.generate_address("challenger")
    k.token.mint(challenger, 3 * (FEE + STAKE))
    with boa.env.prank(challenger):
        k.token.approve(k.reg.address, 3 * (FEE + STAKE))
    juries = []
    for _ in range(3):
        with boa.env.prank(challenger):
            jid = k.reg.challenge(anchor, release)
            # A second jury on the claim while this one is open is refused.
            with boa.reverts("wrong claim state"):
                k.reg.challenge(anchor, release)
        assert jid not in juries and k.reg.claimOfJury(jid) == cid
        juries.append(jid)
        locked = starve(k, mids[9:15])
        mine_with_hashes(6)
        mix_draw(k.jury, jid)
        feed(k, locked)
        assert k.jury.panelOf(jid)[2] == 4, "the jury failed"
        assert k.reg.claimOf(cid)[2] == 1, "the claim reopened"
    assert k.reg.challenges(cid) == 3
