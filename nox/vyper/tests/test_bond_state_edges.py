# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxMachineBond state at its edges: each constructor check alone, the
clients it records, the status an exit sets, the cap doubling at exactly
one year after genesis and its ceiling, and the four genesis release
slots and no fifth."""

import os

import boa
import pytest

from bond_kit import CAP_CEILING, CAP_START, MIN_BOND, ZERO_ADDRESS, Kit
from conftest import SRC, nox_load

YEAR = 31536000
EXITING = 2


@pytest.fixture
def k(token):
    return Kit(token)


def test_an_exit_sets_the_exiting_status(k):
    mid = k.register(0)
    with boa.env.prank(k.b.ownerOf(mid)):
        k.b.requestExit(mid)
    assert k.b.machineOf(mid)[3] == EXITING


def test_the_cap_doubles_at_exactly_one_year(k):
    k.register(0, CAP_START)
    t = k.b.genesis() + YEAR
    boa.env.time_travel(seconds=t - 1 - boa.env.evm.patch.timestamp)
    with boa.reverts("over cap"):
        k.register(1, MIN_BOND)
    boa.env.time_travel(seconds=1)
    assert boa.env.evm.patch.timestamp == t
    k.register(1, MIN_BOND)


def test_four_genesis_release_slots_and_no_fifth(k):
    assert k.b.genesisReleases(3) == b"\x00" * 32
    with pytest.raises(Exception):
        k.b.genesisReleases(4)


def deploy(k, **over):
    args = dict(settlement=k.settlement, jury=k.jury, registry=k.reg.address, clients=[],
                min_bond=MIN_BOND, start=CAP_START, ceiling=CAP_CEILING)
    args.update(over)
    return nox_load(os.path.join(SRC, "NoxMachineBond.vy"), k.token.address, args["settlement"],
                    args["jury"], args["registry"], k.check.address, args["clients"], [],
                    args["min_bond"], args["start"], args["ceiling"], ZERO_ADDRESS)


@pytest.mark.parametrize("field", ["jury", "registry"])
def test_a_zero_jury_or_registry_alone_is_refused(k, field):
    with boa.reverts("zero address"):
        deploy(k, **{field: ZERO_ADDRESS})


@pytest.mark.parametrize("over", [dict(min_bond=0), dict(start=0),
                                  dict(start=CAP_CEILING + 1)])
def test_each_bad_parameter_alone_is_refused(k, over):
    with boa.reverts("bad parameters"):
        deploy(k, **over)


def test_three_clients_are_recorded_with_the_registry_and_a_zero_one_refused(k):
    cs = [boa.env.generate_address(f"client{i}") for i in range(3)]
    b = deploy(k, clients=cs, start=CAP_CEILING)
    assert all(b.isClient(c) for c in [k.reg.address] + cs)
    with boa.reverts("zero address"):
        deploy(k, clients=[cs[0], ZERO_ADDRESS])


def test_the_cap_is_the_start_doubled_below_a_ceiling_it_does_not_reach(token):
    k = Kit(token, cap=(2 * MIN_BOND, 4 * MIN_BOND + 1))
    boa.env.time_travel(seconds=k.b.genesis() + YEAR - boa.env.evm.patch.timestamp)
    with boa.reverts("over cap"):
        k.register(0, 4 * MIN_BOND + 1)
    k.register(0, 4 * MIN_BOND)
