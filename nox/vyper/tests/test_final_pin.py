# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The check of the deploy plan that mainnet $NOX runs its final implementation,
on a fork of Ethereum mainnet (run only with NOX_FORK_RPC; every write goes
to the local EVM over the fork).

$NOX has run the final implementation since block 26,574,147. The live
token is accepted. Each refusal is shown by changing the fork: the proxy
pointed back at V3_2 is refused by its code; a fake implementation that
returns the right version string is refused by its code; the live final
code copied to an address that is not its own __self is refused by that
immutable; and the live token with a non-zero EIP-1967 admin slot is
refused by the slot."""

import os
import sys

import boa
import pytest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_plan  # noqa: E402
from boa.util.abi import Address  # noqa: E402

from fork import BLOCK, RPC, rpc_retry  # noqa: E402
pytestmark = pytest.mark.skipif(not RPC, reason="NOX_FORK_RPC not set")
NOX = deploy_plan.NOX_MAINNET
V3_2 = "0x893db5816d98632728C1432083514AE58A0e83bf"

FAKE = """
# pragma version 0.4.3
@external
@pure
def noxVersion() -> String[32]:
    return "NONOS_NOX_FINAL"

@external
def upgradeToAndCall(impl: address, data: Bytes[64]):
    raise "closed"
"""


def fork():
    boa.fork(RPC, block_identifier=BLOCK, allow_dirty=True)


def live_impl():
    return "0x" + boa.env.evm.get_storage(Address(NOX), deploy_plan.IMPL_SLOT).to_bytes(32, "big")[12:].hex()


def refused(match):
    with pytest.raises(SystemExit, match=match) as e:
        deploy_plan.token_ok(NOX)
    return str(e.value)


@rpc_retry
def test_mainnet_runs_the_final_implementation():
    fork()
    deploy_plan.token_ok(NOX)


@rpc_retry
def test_v3_2_behind_the_proxy_is_refused_by_its_code():
    fork()
    boa.env.evm.set_storage(Address(NOX), deploy_plan.IMPL_SLOT, int(V3_2, 16))
    msg = refused("expected the final implementation")
    assert str(deploy_plan.FINAL_PIN["runtime_length"]) in msg


@rpc_retry
def test_a_fake_with_the_right_version_string_is_refused():
    fork()
    fake = boa.loads(FAKE)
    assert fake.noxVersion() == deploy_plan.FINAL_VERSION
    boa.env.evm.set_storage(Address(NOX), deploy_plan.IMPL_SLOT, int(str(fake.address), 16))
    msg = refused("has code")
    assert str(fake.address).lower() in msg.lower()


@rpc_retry
def test_the_final_code_at_another_address_is_refused_by_its_immutable():
    """The live final runtime copied to an address that is not its own
    __self: the masked words would match, so the immutable check refuses it."""
    fork()
    impl = live_impl()
    other = "0x00000000000000000000000000000000000F1A11"
    boa.env.set_code(other, boa.env.evm.get_code(Address(impl)))
    boa.env.evm.set_storage(Address(NOX), deploy_plan.IMPL_SLOT, int(other, 16))
    msg = refused("UUPSUpgradeable.__self")
    assert impl[2:].lower() in msg.lower()


@rpc_retry
def test_a_set_admin_slot_is_refused():
    fork()
    boa.env.evm.set_storage(Address(NOX), deploy_plan.ADMIN_SLOT, 1)
    refused("admin slot")
