#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Writes userland/nonos_nox_config/src/escrow_pins.rs: the
FORWARDER_INITCODE_HASH() of NoxChunkEscrow on each chain the set is
deployed on, read from the set the pinned vyper compiles, never typed in.

The hash is keccak256 of the clone initcode around the forwarder address,
so it is per deployment. Today the devnet (chain 31337) is the only one:
deploy_plan deploys the set in a local titanoboa EVM from the devnet
inputs of tools/devnet.py (the first anvil account at nonce 0 and the same
configuration), so every address is the devnet one, and the escrow at the
address userland/nonos_nox_config/src/deploy/devnet.rs names answers the
hash. The local EVM has no mainnet $NOX: the test token (tests/harness/
token.vy) runs at its address, and the final implementation checks of
deploy_plan are waived ("token_final_required": false). Neither changes an
address or a byte of the escrow or the forwarder.

  python3 -I tools/escrow_pins.py            writes the file
  python3 -I tools/escrow_pins.py --check    compares, exits 1 on any difference"""

import contextlib
import os
import subprocess
import sys

import boa
from boa.util.abi import Address

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import deploy_plan  # noqa: E402
import devnet  # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, ".."))
REPO = os.path.normpath(os.path.join(ROOT, "..", ".."))
OUT = os.path.join(REPO, "userland", "nonos_nox_config", "src", "escrow_pins.rs")
DEVNET_RS = os.path.join(REPO, "userland", "nonos_nox_config", "src", "deploy", "devnet.rs")
TOKEN = os.path.join(ROOT, "tests", "harness", "token.vy")
LICENSE = """// NONOS Operating System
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
"""


def devnet_escrow():
    """The escrow address the OS pins for the devnet."""
    with open(DEVNET_RS) as f:
        for line in f:
            if line.startswith("const ESCROW:"):
                return "0x" + line.split('"')[1]
    raise SystemExit(f"no ESCROW in {DEVNET_RS}")


@contextlib.contextmanager
def devnet_evm():
    """The current titanoboa EVM run as the devnet chain; its state, chain id
    and time are restored after."""
    patch = boa.env.evm.patch
    chain, now = patch.chain_id, patch.timestamp
    with boa.env.anchor():
        patch.chain_id = devnet.CHAIN
        try:
            yield
        finally:
            patch.chain_id, patch.timestamp = chain, now


def deploy(clock=None):
    """The devnet set, deployed in the current titanoboa EVM (inside
    devnet_evm) from the inputs of tools/devnet.py, the test token at the
    $NOX address. Answers the addresses by contract name and the token.
    With a clock, clock(i) runs before the i-th transaction, to set the
    block it lands in (tools/code_pins.py)."""
    cfg = dict(devnet.config(), token_final_required=False)
    token = boa.load_partial(TOKEN)
    boa.env.set_code(Address(cfg["token"]), boa.env.get_code(token.deploy(0).address))
    p = deploy_plan.plan(cfg)
    boa.env.evm.vm.state.set_nonce(bytes.fromhex(cfg["deployer"][2:]), int(cfg["nonce"]))
    for i, tx in enumerate(p["transactions"]):
        if clock:
            clock(i)
        with boa.env.prank(p["deployer"]):
            addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(tx["data"][2:]))
        if str(addr) != tx["address"]:
            raise SystemExit(f"{tx['contract']} landed at {addr}, planned {tx['address']}")
    deploy_plan.self_check(p)
    at = {tx["contract"]: tx["address"] for tx in p["transactions"]}
    if at["NoxChunkEscrow"].lower() != devnet_escrow():
        raise SystemExit(f"NoxChunkEscrow at {at['NoxChunkEscrow']}, devnet.rs pins {devnet_escrow()}")
    return at, token.at(cfg["token"])


def devnet_pin():
    """The escrow, the forwarder and FORWARDER_INITCODE_HASH() on the devnet,
    read from a deployment that leaves no state behind."""
    with devnet_evm():
        at, _ = deploy()
        e = deploy_plan._at("NoxChunkEscrow", at["NoxChunkEscrow"])
        return at["NoxChunkEscrow"], at["NoxDepositForwarder"], bytes(e.FORWARDER_INITCODE_HASH())


def render():
    version = subprocess.run(["vyper", "--version"], capture_output=True, text=True,
                             check=True).stdout.strip()
    escrow, forwarder, h = devnet_pin()
    return LICENSE + f"""
// Generated by nox/vyper/tools/escrow_pins.py with vyper {version}.
// Do not edit: `python3 -I nox/vyper/tools/escrow_pins.py` writes it, and
// `python3 -I nox/vyper/tools/escrow_pins.py --check` fails on any difference.

//! FORWARDER_INITCODE_HASH() of NoxChunkEscrow on each chain the set is
//! deployed on, as the set the pinned compiler builds answers it after
//! deploy_plan deploys it from the deployment inputs of that chain. A chain with
//! no entry here has no pinned hash, and the OS refuses its escrow orders.

/// The devnet (31337): NoxChunkEscrow at {escrow.lower()}, its
/// NoxDepositForwarder at {forwarder.lower()}.
#[cfg(feature = "devnet")]
pub(crate) const DEVNET: [u8; 32] =
    crate::hex::hex32("{h.hex()}");
"""


def main(argv):
    text = render()
    if argv[1:] == ["--check"]:
        try:
            with open(OUT) as f:
                same = f.read() == text
        except FileNotFoundError:
            same = False
        print("escrow_pins: " + ("up to date" if same else "differs from the compiler"))
        return 0 if same else 1
    with open(OUT, "w") as f:
        f.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
