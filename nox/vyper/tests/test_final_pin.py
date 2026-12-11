# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The check of the deploy plan that mainnet $NOX runs its final implementation,
on a fork of Ethereum mainnet (run only with NOX_FORK_RPC; every write goes
to the local EVM over the fork).

Each refusal is shown: the implementation of the today is refused by its code;
a fake implementation that returns the right version string is refused by
its code; the code of the final at an address that is not its own __self is
refused by that immutable; the final implementation with a non-zero EIP-1967 admin slot
is refused by the slot. With NOX_FINAL_BIN, the final implementation behind
the proxy, upgraded as batch 2 does, is accepted. An open upgrade path with
the pinned code cannot be built: the pinned code has none, which is why the
code hash is the check that carries the weight."""

import os
import sys

import boa
import pytest
from eth_hash.auto import keccak

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_plan  # noqa: E402
from boa.util.abi import Address  # noqa: E402

RPC = os.environ.get("NOX_FORK_RPC")
BLOCK = os.environ.get("NOX_FORK_BLOCK")
pytestmark = pytest.mark.skipif(not RPC, reason="NOX_FORK_RPC not set")
NOX = deploy_plan.NOX_MAINNET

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
    boa.fork(RPC, block_identifier=int(BLOCK) if BLOCK else "latest", allow_dirty=True)


def refused(match):
    with pytest.raises(SystemExit, match=match) as e:
        deploy_plan.token_ok(NOX)
    return str(e.value)


def test_todays_implementation_is_refused_by_its_code():
    fork()
    msg = refused("expected the final implementation")
    assert str(deploy_plan.FINAL_PIN["runtime_length"]) in msg


def test_a_fake_with_the_right_version_string_is_refused():
    fork()
    fake = boa.loads(FAKE)
    assert fake.noxVersion() == deploy_plan.FINAL_VERSION
    boa.env.evm.set_storage(Address(NOX), deploy_plan.IMPL_SLOT, int(str(fake.address), 16))
    msg = refused("has code")
    assert str(fake.address).lower() in msg.lower()


@pytest.mark.skipif(not os.environ.get("NOX_FINAL_BIN"), reason="NOX_FINAL_BIN not set")
def test_the_final_code_at_another_address_is_refused_by_its_immutable():
    """The runtime of the final copied to an address that is not its own __self:
    the masked words would match, so the immutable check is what refuses it."""
    fork()
    code = bytes.fromhex(open(os.environ["NOX_FINAL_BIN"]).read().strip().removeprefix("0x"))
    impl, _ = boa.env.deploy_code(bytecode=code)
    other = "0x00000000000000000000000000000000000F1A11"
    boa.env.set_code(other, boa.env.evm.get_code(Address(str(impl))))
    boa.env.evm.set_storage(Address(NOX), deploy_plan.IMPL_SLOT, int(other, 16))
    msg = refused("UUPSUpgradeable.__self")
    assert str(impl)[2:].lower() in msg.lower()


@pytest.mark.skipif(not os.environ.get("NOX_FINAL_BIN"), reason="NOX_FINAL_BIN not set")
def test_the_final_implementation_is_accepted_and_a_set_admin_slot_refused():
    fork()
    code = bytes.fromhex(open(os.environ["NOX_FINAL_BIN"]).read().strip().removeprefix("0x"))
    impl, _ = boa.env.deploy_code(bytecode=code)
    data = keccak(b"upgradeToAndCall(address,bytes)")[:4] + bytes(12) + bytes.fromhex(str(impl)[2:]) + \
        (64).to_bytes(32, "big") + (4).to_bytes(32, "big") + keccak(b"initializeFinal()")[:4] + bytes(28)
    boa.env.raw_call(NOX, sender=deploy_plan.SAFE, data=data)
    deploy_plan.token_ok(NOX)
    boa.env.evm.set_storage(Address(NOX), deploy_plan.ADMIN_SLOT, 1)
    refused("admin slot")
