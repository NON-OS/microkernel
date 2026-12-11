# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""N1, on the deployed set: the contracts tools/deploy_plan.py deploys from
the devnet inputs hold no owner, admin, pause, upgrade, role or setter.
Each deployed runtime is the compiled runtime followed by its immutables,
so the compiler ABI is its whole surface; no privileged name is in any ABI
and no privileged selector is anywhere in the deployed bytes; no runtime
executes DELEGATECALL, CALLCODE or SELFDESTRUCT, and the one contract
created at run time is the EIP-1167 deposit clone, whose implementation is
fixed in its code. No transaction leaves the test EVM."""

import json
import os
import re
import subprocess
import sys

import boa
import pytest
from eth_utils import keccak

from conftest import SRC

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import escrow_pins  # noqa: E402

# Signatures of owner, admin, pause, upgrade, role and rescue functions in
# the common libraries; none may be reachable in the set.
PRIVILEGED = [
    "owner()", "pendingOwner()", "transferOwnership(address)", "renounceOwnership()",
    "acceptOwnership()", "setOwner(address)", "admin()", "changeAdmin(address)",
    "setAdmin(address)", "implementation()", "upgradeTo(address)",
    "upgradeToAndCall(address,bytes)", "pause()", "unpause()", "paused()",
    "grantRole(bytes32,address)", "revokeRole(bytes32,address)", "renounceRole(bytes32,address)",
    "hasRole(bytes32,address)", "setFee(uint256)", "setFees(uint256,uint256)",
    "setTreasury(address)", "setGuardian(address)", "setVerifier(address)", "setCap(uint256)",
    "emergencyWithdraw()", "rescueTokens(address,uint256)", "sweep(address)", "kill()",
    "destroy()", "initialize()", "mint(address,uint256)", "blacklist(address)",
]
SETTER = re.compile(r"^(set|update|change|configure)[A-Z_]")
WORDS = re.compile(r"owner$|admin|pause|upgrade|role|guardian|rescue|sweep|kill|destroy|"
                   r"blacklist|whitelist|implementation|governor|timelock|emergency|migrat", re.I)
# A setter that writes only the caller record, never a parameter of the set;
# formal/Formal/Nox/Deploy.lean marks each open_.
OWN_RECORD = {("NoxProofBounty", "setSealKey")}
DEPLOY_LEAN = os.path.join(HERE, "..", "..", "..", "formal", "Formal", "Nox", "Deploy.lean")
# EIP-1167, from the EIP itself: the creation loader, then the runtime
# around the 20-byte implementation.
EIP1167_LOADER = bytes.fromhex("602d3d8160093d39f3")
EIP1167_HEAD = bytes.fromhex("363d3d373d3d3d363d73")
EIP1167_TAIL = bytes.fromhex("5af43d82803e903d91602b57fd5bf3")


def compiled(name, fmt):
    return subprocess.run(["vyper", "-p", SRC, "-f", fmt, os.path.join(SRC, name + ".vy")],
                          capture_output=True, text=True, check=True).stdout


@pytest.fixture(scope="module")
def deployed():
    with escrow_pins.devnet_evm():
        at, _ = escrow_pins.deploy()
        code = {n: bytes(boa.env.get_code(a)) for n, a in at.items()}
        escrow = escrow_pins.deploy_plan._at("NoxChunkEscrow", at["NoxChunkEscrow"])
        clone = bytes(escrow.FORWARDER_INITCODE_HASH())
    return at, code, clone


def test_the_deployed_code_is_the_compiled_code(deployed):
    _, code, _ = deployed
    assert len(code) >= 12, sorted(code)
    for name, runtime in code.items():
        want = bytes.fromhex(compiled(name, "bytecode_runtime").strip()[2:])
        assert runtime.startswith(want), f"{name}: deployed runtime is not the compiled one"


def privileged_names(name, abi):
    """The functions of `abi` that look privileged and are not own-record."""
    return [f["name"] for f in abi if f["type"] == "function"
            and (SETTER.search(f["name"]) or WORDS.search(f["name"]))
            and (name, f["name"]) not in OWN_RECORD]


def privileged_selectors(runtime):
    return [sig for sig in PRIVILEGED if keccak(text=sig)[:4] in runtime]


def test_no_privileged_function_in_any_abi(deployed):
    _, code, _ = deployed
    lean = open(DEPLOY_LEAN).read()
    for name in code:
        assert privileged_names(name, json.loads(compiled(name, "abi"))) == [], name
    for _, fn in OWN_RECORD:
        assert re.search(rf"\"{fn}\", open_", lean), f"{fn} not open_ in Deploy.lean"


def test_no_privileged_selector_in_the_deployed_bytes(deployed):
    _, code, _ = deployed
    for name, runtime in code.items():
        assert privileged_selectors(runtime) == [], name


OWNED = """# pragma version 0.4.3
owner: public(address)
fee: public(uint256)
paused: public(bool)
@deploy
def __init__():
    self.owner = msg.sender
@external
def setFee(f: uint256):
    assert msg.sender == self.owner
    self.fee = f
@external
def pause():
    assert msg.sender == self.owner
    self.paused = True
"""


def test_the_checks_refuse_an_owned_contract():
    c = boa.loads(OWNED)
    abi = [{"type": "function", "name": n} for n in ("owner", "fee", "paused", "setFee", "pause")]
    assert privileged_names("Owned", abi) == ["owner", "paused", "setFee", "pause"]
    found = privileged_selectors(bytes(boa.env.get_code(c.address)))
    assert {"owner()", "pause()", "paused()", "setFee(uint256)"} <= set(found)


def test_no_runtime_delegates_calls_code_or_self_destructs(deployed):
    _, code, _ = deployed
    creates = {}
    for name in code:
        ir = compiled(name, "ir_runtime")
        ops = re.findall(r"\b(delegatecall|callcode|selfdestruct|create2|create)\b", ir)
        assert not {"delegatecall", "callcode", "selfdestruct"} & set(ops), name
        if ops:
            creates[name] = ops
    assert creates == {"NoxChunkEscrow": ["create2"]}


def test_the_deposit_clone_is_eip_1167_fixed_to_the_forwarder(deployed):
    at, code, clone = deployed
    forwarder = bytes.fromhex(at["NoxDepositForwarder"][2:])
    assert clone == keccak(EIP1167_LOADER + EIP1167_HEAD + forwarder + EIP1167_TAIL)
    with boa.env.anchor():
        made, _ = boa.env.deploy_code(bytecode=EIP1167_LOADER + EIP1167_HEAD + forwarder + EIP1167_TAIL)
        runtime = bytes(boa.env.get_code(made))
    assert runtime == EIP1167_HEAD + forwarder + EIP1167_TAIL
    assert b"\x55" not in runtime  # no SSTORE: nothing in the clone can change


def test_no_flow_credits_an_address_the_configuration_names(deployed):
    """Review T1: the set names one recipient at deployment, the team, held
    only by the settlement and the escrow for its fixed share. What a
    treasury received is burned, so no contract carries a treasury, and a
    configuration that names one is refused."""
    at, code, _ = deployed
    cfg = escrow_pins.devnet.config()
    named = {k for k, v in cfg.items() if isinstance(v, str) and re.fullmatch(r"0x[0-9a-fA-F]{40}", v)}
    assert named == {"deployer", "token", "team"}
    team = bytes.fromhex(cfg["team"][2:])
    holders = {n for n, runtime in code.items() if team in runtime}
    assert holders == {"NoxWorkSettlement", "NoxChunkEscrow"}
    for name in code:
        abi = json.loads(compiled(name, "abi"))
        assert not [f for f in abi if "treasury" in f.get("name", "").lower()], name
    with pytest.raises(SystemExit, match="treasury"):
        escrow_pins.deploy_plan.plan(dict(cfg, treasury=cfg["team"]))
