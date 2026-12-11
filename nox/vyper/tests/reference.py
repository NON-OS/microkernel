# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The Solidity reference NoxWorkSettlement (nox/package), deployed from its
forge artifact next to the Vyper contract, each paired with its own test
bond. The reference runs with its fee fixed at 10% (1000 basis points)."""

import json
import os

import boa
import pytest
from boa.contracts.abi.abi_contract import ABIContractFactory
from eth_abi import encode

from conftest import CAP_START, HERE, nox_load
from market import SEAT, Market, build, next_address

ARTIFACT = os.path.join(HERE, "..", "..", "package", "contracts", "out",
                        "NoxWorkSettlement.sol", "NoxWorkSettlement.json")
FEE_BPS = 1000
ROLE = boa.env.generate_address("timelock")


BUILD = ("forge reference not built: run `cd nox/package/contracts && "
         "python3 -I tools/fetch_deps.py && forge build --no-lint`")


def available(path=ARTIFACT):
    return os.path.exists(path)


def gate(path=ARTIFACT):
    """The mark for a test that runs against the forge-built reference: none
    when it is built; a skip naming the build command when it is not; and,
    with NOX_REQUIRE_REFERENCE=1 (CI), a failure at collection, so CI never
    passes by skipping."""
    if available(path):
        return pytest.mark.skipif(False, reason="")
    if os.environ.get("NOX_REQUIRE_REFERENCE") == "1":
        raise RuntimeError(f"NOX_REQUIRE_REFERENCE=1 and {BUILD}")
    return pytest.mark.skip(reason=BUILD)


def build_reference(token, treasury):
    """Deploys the reference at 10% with a cap equal to the Vyper start."""
    with open(ARTIFACT) as f:
        art = json.load(f)
    eoa = str(boa.env.eoa)
    planned = next_address(eoa, 1)
    bond = nox_load(os.path.join(HERE, "harness", "bond.vy"), planned, SEAT)
    args = encode(
        ["address", "address", "address", "address", "address", "address", "uint16",
         "uint256", "uint256"],
        [token.address, bond.address, "0x" + "00" * 20, treasury, ROLE, ROLE, FEE_BPS,
         0, CAP_START],
    )
    code = bytes.fromhex(art["bytecode"]["object"].removeprefix("0x")) + args
    addr, _ = boa.env.deploy_code(bytecode=code)
    assert str(addr) == planned
    factory = ABIContractFactory.from_abi_dict(art["abi"], name="NoxWorkSettlementRef")
    return Market(token, bond, factory.at(addr), treasury)


def build_pair(token, team):
    return build(token, team), build_reference(token, team)


JURY_ARTIFACT = os.path.join(HERE, "..", "..", "package", "contracts", "out",
                             "NoxJury.sol", "NoxJury.json")


def _deploy_artifact(path, types, values, name):
    with open(path) as f:
        art = json.load(f)
    code = bytes.fromhex(art["bytecode"]["object"].removeprefix("0x")) + encode(types, values)
    addr, _ = boa.env.deploy_code(bytecode=code)
    return ABIContractFactory.from_abi_dict(art["abi"], name=name).at(addr)


def build_reference_court(token, team, jury_fee):
    """Reference bond (the test double), settlement at 10% and NoxJury, paired
    with each other at deployment as the product are."""
    eoa = str(boa.env.eoa)
    planned = next_address(eoa, 1)
    planned_jury = next_address(eoa, 2)
    bond = nox_load(os.path.join(HERE, "harness", "bond.vy"), planned, SEAT)
    bond.pair_jury(planned_jury, token.address)
    s = _deploy_artifact(ARTIFACT, ["address", "address", "address", "address", "address",
                                    "address", "uint16", "uint256", "uint256"],
                         [token.address, bond.address, planned_jury, team, ROLE, ROLE, FEE_BPS,
                          jury_fee, CAP_START], "NoxWorkSettlementRef")
    jury = _deploy_artifact(JURY_ARTIFACT, ["address", "address", "address[]"],
                            [bond.address, s.address, []], "NoxJuryRef")
    assert str(s.address) == planned and str(jury.address) == planned_jury
    m = Market(token, bond, s, team)
    m.jury = jury
    return m
