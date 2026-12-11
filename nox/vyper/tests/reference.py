# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The Solidity reference NoxWorkSettlement (nox/package), deployed from its
forge artifact next to the Vyper contract, each paired with its own test
bond. The reference runs with its fee fixed at 10% (1000 basis points)."""

import json
import os

import boa
from boa.contracts.abi.abi_contract import ABIContractFactory
from eth_abi import encode

from conftest import CAP_START, HERE
from market import SEAT, Market, build, next_address

ARTIFACT = os.path.join(HERE, "..", "..", "package", "contracts", "out",
                        "NoxWorkSettlement.sol", "NoxWorkSettlement.json")
FEE_BPS = 1000
ROLE = boa.env.generate_address("timelock")


def available():
    return os.path.exists(ARTIFACT)


def build_reference(token, treasury):
    """Deploys the reference at 10% with a cap equal to the Vyper start."""
    with open(ARTIFACT) as f:
        art = json.load(f)
    eoa = str(boa.env.eoa)
    planned = next_address(eoa, 1)
    bond = boa.load(os.path.join(HERE, "harness", "bond.vy"), planned, SEAT)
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
