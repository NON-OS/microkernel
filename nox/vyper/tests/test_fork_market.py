# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The marketplace on a fork of Ethereum mainnet (release item E-12), run
only when NOX_FORK_RPC names an RPC endpoint (read-only: every transaction
here is executed in the local EVM over the fork, none is sent).

The nine contracts are deployed exactly as tools/deploy_plan.py plans them,
and the plan self-check passes on the fork. The supply of NOX v2 is the old
the real total supply of token at the fork block, split in this run snapshot
between a buyer and one other holder. Both claim their v2. A machine
registers with a TPM quote (the P-256 check runs on tests/p256.py EIP-7951
stand-in at 0x100: the Python EVM executing the fork has no P256VERIFY,
which mainnet answers), warms, and
lists a paid package. The buyer buys it, the seller withdraws the price
less the 10% fee, and the parts of the fee reach their pools."""

import hashlib
import json
import os
import sys

import boa
import pytest
from eth_hash.auto import keccak
from eth_keys import keys

import p256
from bond_kit import CAPSULES, DIGEST, MIN_BOND, Kit, leaf, tree
from test_bond_tpm import quote, selection
from test_nox_access import PAID, listed, withdrawn

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_plan  # noqa: E402
from snapshot_root import snapshot  # noqa: E402

RPC = os.environ.get("NOX_FORK_RPC")
BLOCK = int(os.environ.get("NOX_FORK_BLOCK", "26571166"))
OLD = "0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA"
ERC20 = [{"name": n, "type": "function", "stateMutability": "view", "inputs": [],
          "outputs": [{"name": "", "type": "uint256"}]} for n in ("totalSupply",)]
pytestmark = pytest.mark.skipif(not RPC, reason="NOX_FORK_RPC not set")


class Funds:
    """The kit token for the bond of a machine: NOX v2 moved from a holder who
    claimed it, never minted."""

    def __init__(self, v2, holder):
        self.v2, self.holder, self.address = v2, holder, v2.address

    def mint(self, who, amount):
        with boa.env.prank(self.holder):
            self.v2.transfer(who, amount)

    def approve(self, spender, amount):
        return self.v2.approve(spender, amount)

    def balanceOf(self, who):
        return self.v2.balanceOf(who)


def machines(n):
    k = Kit.__new__(Kit)
    k.keys = [p256.keypair(300 + i) for i in range(n)]
    k.eks = [keccak(b"fork-ek%d" % i) for i in range(n)]
    k.levels = tree([leaf(e, x, y) for e, (_, x, y) in zip(k.eks, k.keys)])
    k.ops = [keys.PrivateKey(keccak(b"fork-op%d" % i)) for i in range(n)]
    k.q = quote(b"\x00" * 32)
    k.image = k.image_of(DIGEST)
    k.release = k.release_of(DIGEST)
    return k


def test_a_listing_is_bought_and_paid_on_a_mainnet_fork():
    boa.fork(RPC, block_identifier=BLOCK)
    p256.install()
    supply = boa.loads_abi(json.dumps(ERC20), name="Old").at(OLD).totalSupply()
    assert supply > 0
    buyer, rest = boa.env.generate_address("buyer"), boa.env.generate_address("rest")
    snap = snapshot({"block": BLOCK, "total_supply": supply, "contracts": {},
                     "balances": {str(buyer): 1000 * 10**18, str(rest): supply - 1000 * 10**18}})
    k = machines(1)
    me = boa.env.generate_address("deployer")
    cfg = {
        "deployer": str(me), "nonce": boa.env.evm.vm.state.get_nonce(bytes.fromhex(str(me)[2:])),
        "v2": {"name": "NOX", "symbol": "NOX", "decimals": 18}, "snapshot": snap,
        "treasury": str(boa.env.generate_address("treasury")),
        "team": str(boa.env.generate_address("team")),
        "enrol_roots": [k.levels[-1][0].hex()],
        "genesis_images": [{"pcr_select_hash": hashlib.sha256(selection(k.q)).hexdigest(),
                            "pcr_digest": DIGEST.hex(),
                            "capsule_measurements": [c.hex() for c in CAPSULES]}],
        "min_bond": MIN_BOND, "bond_cap_start": 10**25, "bond_cap_ceiling": 10**26,
        "cap_start": 10**24, "cap_ceiling": 10**27, "jury_fee": 10**17,
        "registry_jury_fee": 10**17, "registry_stake": 10**18,
    }
    p = deploy_plan.plan(cfg)
    assert p["genesis_releases"] == ["0x" + k.release.hex()]
    for tx in p["transactions"]:
        with boa.env.prank(p["deployer"]):
            addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(tx["data"][2:]))
        assert str(addr) == tx["address"]
    assert len(deploy_plan.self_check(p)) == 27
    at = {tx["contract"]: tx["address"] for tx in p["transactions"]}
    v2 = deploy_plan._at("NoxToken", at["NoxToken"])
    claim = deploy_plan._at("NoxClaim", at["NoxClaim"])
    for who in (buyer, rest):
        c = snap["claims"][str(who)]
        claim.claim(str(who), c["amount"], [bytes.fromhex(x[2:]) for x in c["proof"]])
    assert v2.balanceOf(buyer) == 1000 * 10**18 and v2.balanceOf(claim.address) == 0

    k.token = Funds(v2, rest)
    k.b = deploy_plan._at("NoxMachineBond", at["NoxMachineBond"])
    k.s = deploy_plan._at("NoxWorkSettlement", at["NoxWorkSettlement"])
    mid = k.register(0, 10 * MIN_BOND, anchor=b"\x00" * 32)
    boa.env.time_travel(seconds=7 * 86400)
    k.b.warm(mid)
    assert k.b.isActive(mid)

    seller, price = boa.env.generate_address("seller"), 7 * 10**18 + 3
    lid = listed(k, 0, PAID, price, seller)
    with boa.env.prank(buyer):
        v2.approve(k.s.address, price)
        k.s.buy(lid, price)
    fee = price // 10
    assert withdrawn(k, k.s, seller, "withdraw_credit") == price - fee
    assert v2.balanceOf(k.s.address) >= k.s.held() + k.s.total_credit()
    assert v2.totalSupply() == supply
