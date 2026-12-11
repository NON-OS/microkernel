# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The marketplace on a fork of Ethereum mainnet (release item E-12), run
only when NOX_FORK_RPC names an RPC endpoint (read-only: every transaction
here is executed in the local EVM over the fork, none is sent).

The twelve contracts are deployed exactly as tools/deploy_plan.py plans them,
on the live $NOX token, and the plan self-check passes on the fork. The
buyer and the operator of the machine are paid real $NOX from a holder (the
listed the balance of the pair; nothing is minted). $NOX has run its final
implementation since block 26,574,147; the run is made twice, without and
with the plan requiring it. On a fork of an earlier block, NOX_FINAL_BIN
(the creation code of the final) lets the second run upgrade the fork first,
through the Safe, as batch 2 did.
A machine
registers with a TPM quote (the P-256 check runs on tests/p256.py EIP-7951
stand-in at 0x100: the Python EVM executing the fork has no P256VERIFY,
which mainnet answers), warms, and
lists a paid package. The buyer buys it, the payment arrives whole, the
seller withdraws the price less the 10% fee, and the supply is unchanged.
The buyer then funds a chunk escrow order through its CREATE2 deposit
address, the payee delivers the key and, after the dispute window, is paid
the amount less the fee; and a proof bounty posted with $NOX and judged
with nothing revealed returns the reward and the fee to its poster. The
the operator of the machine publishes a release in the listing registry, which the
log reader and releaseOf see, anchors its proof root, and withdraws it;
no $NOX moves in either."""

import hashlib
import json
import os
import sys

import boa
import pytest
from eth_hash.auto import keccak
from eth_keys import keys

import escrow_kit as ek
import p256
from bounty_kit import bounty_id
from bond_kit import CAPSULES, DIGEST, MIN_BOND, Kit, leaf, tree
from test_bond_tpm import quote, selection
from test_nox_access import PAID, listed, withdrawn

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_plan  # noqa: E402

from fork import BLOCK, RPC, rpc_retry  # noqa: E402
NOX = deploy_plan.NOX_MAINNET
PAIR = "0x07CE5889D2EB681Af3bD61db24Ab2602c502Bd1B"   # the listed V2 pair: a real holder
SAFE = "0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc"
IMPL_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc
ERC20 = [{"name": n, "type": "function", "stateMutability": m, "inputs": [{"name": a, "type": t} for a, t in i],
          "outputs": [{"name": "", "type": o}] if o else []}
         for n, m, i, o in (("totalSupply", "view", [], "uint256"), ("decimals", "view", [], "uint8"),
                            ("balanceOf", "view", [("a", "address")], "uint256"),
                            ("transfer", "nonpayable", [("to", "address"), ("v", "uint256")], "bool"),
                            ("approve", "nonpayable", [("s", "address"), ("v", "uint256")], "bool"),
                            ("noxVersion", "pure", [], "string"),
                            ("upgradeToAndCall", "payable", [("i", "address"), ("d", "bytes")], ""))]
pytestmark = pytest.mark.skipif(not RPC, reason="NOX_FORK_RPC not set")


class Funds:
    """The kit token for the bond of a machine: real $NOX moved from a holder,
    never minted."""

    def __init__(self, nox, holder):
        self.nox, self.holder, self.address = nox, holder, nox.address

    def mint(self, who, amount):
        with boa.env.prank(self.holder):
            self.nox.transfer(who, amount)

    def approve(self, spender, amount):
        return self.nox.approve(spender, amount)

    def balanceOf(self, who):
        return self.nox.balanceOf(who)


def to_final(nox):
    """The final implementation behind the proxy of the fork: already there on a
    block from 26,574,147 on; on an earlier block, upgraded to it through the
    Safe, as batch 2 did, which needs NOX_FINAL_BIN."""
    if nox.noxVersion() != "NONOS_NOX_FINAL":
        if not os.environ.get("NOX_FINAL_BIN"):
            pytest.skip("a block before the final upgrade, and NOX_FINAL_BIN not set")
        code = bytes.fromhex(open(os.environ["NOX_FINAL_BIN"]).read().strip().removeprefix("0x"))
        impl, _ = boa.env.deploy_code(bytecode=code)
        with boa.env.prank(SAFE):
            nox.upgradeToAndCall(str(impl), keccak(b"initializeFinal()")[:4])
    assert nox.noxVersion() == "NONOS_NOX_FINAL"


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


def deployed(final):
    """The plan deployed on the fork, with or without the final token
    required, and 25 machines of the kit registered and warmed: the
    token, its supply, a buyer holding 1000 $NOX, the kit, the addresses of
    the plan by contract, and the machine id."""
    boa.fork(RPC, block_identifier=BLOCK, allow_dirty=True)
    p256.install()
    nox = boa.loads_abi(json.dumps(ERC20), name="NOX").at(NOX)
    if final:
        to_final(nox)
    supply = nox.totalSupply()
    assert supply > 0 and nox.decimals() == 18
    buyer = boa.env.generate_address("buyer")
    with boa.env.prank(PAIR):
        nox.transfer(buyer, 1000 * 10**18)
    # 25 machines: the jury minimum new jury work needs (review J2).
    k = machines(25)
    me = boa.env.generate_address("deployer")
    cfg = {
        "deployer": str(me), "nonce": boa.env.evm.vm.state.get_nonce(bytes.fromhex(str(me)[2:])),
        "token": NOX, "token_final_required": final,
        "team": str(boa.env.generate_address("team")),
        "enrol_roots": [k.levels[-1][0].hex()],
        "genesis_images": [{"pcr_select_hash": hashlib.sha256(selection(k.q)).hexdigest(),
                            "pcr_digest": DIGEST.hex(),
                            "capsule_measurements": [c.hex() for c in CAPSULES]}],
        "min_bond": MIN_BOND, "bond_cap_start": 10**25, "bond_cap_ceiling": 10**26,
        "cap_start": 10**24, "cap_ceiling": 10**27, "jury_fee": 10**17,
        "registry_jury_fee": 10**17, "registry_stake": 10**18,
        "bounty_jury_fee": 10**17, "enrol_jury_fee": 10**17, "escrow_cap_start": 10**24, "escrow_cap_ceiling": 10**27,
    }
    p = deploy_plan.plan(cfg)
    assert p["genesis_releases"] == ["0x" + k.release.hex()]
    for tx in p["transactions"]:
        with boa.env.prank(p["deployer"]):
            addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(tx["data"][2:]))
        assert str(addr) == tx["address"]
    # 40 checks: review T1 removed the bond and bounty treasury checks.
    assert len(deploy_plan.self_check(p)) == 40
    at = {tx["contract"]: tx["address"] for tx in p["transactions"]}
    assert nox.balanceOf(buyer) == 1000 * 10**18

    k.token = Funds(nox, PAIR)
    k.b = deploy_plan._at("NoxMachineBond", at["NoxMachineBond"])
    k.s = deploy_plan._at("NoxWorkSettlement", at["NoxWorkSettlement"])
    mid = k.register(0, 10 * MIN_BOND, anchor=b"\x00" * 32)
    rest = [k.register(i, MIN_BOND, anchor=b"\x00" * 32) for i in range(1, 25)]
    boa.env.time_travel(seconds=7 * 86400)
    for m in [mid] + rest:
        k.b.warm(m)
    # Warmed weight counts from the next epoch (reviews J1 and J2).
    boa.env.time_travel(blocks=7200)
    assert k.b.isActive(mid) and k.b.juryReady()
    return nox, supply, buyer, k, at, mid


@pytest.mark.parametrize("final", [False, True])
@rpc_retry
def test_a_listing_is_bought_and_paid_on_a_mainnet_fork(final):
    nox, supply, buyer, k, at, mid = deployed(final)
    seller, price = boa.env.generate_address("seller"), 7 * 10**18 + 3
    lid = listed(k, 0, PAID, price, seller)
    before = nox.balanceOf(k.s.address)
    with boa.env.prank(buyer):
        nox.approve(k.s.address, price)
        k.s.buy(lid, price)
    assert nox.balanceOf(k.s.address) - before == price   # the payment arrives whole
    fee = price // 10
    assert withdrawn(k, k.s, seller, "withdraw_credit") == price - fee
    assert nox.balanceOf(k.s.address) >= k.s.held() + k.s.total_credit()
    assert nox.totalSupply() == supply

    e = deploy_plan._at("NoxChunkEscrow", at["NoxChunkEscrow"])
    pkg = ek.Package(b"package" * 300, keccak(b"fork-key"))
    payee, refund_to = boa.env.generate_address("payee"), boa.env.generate_address("refund")
    amount = 5 * 10**18 + 1
    t = ek.terms(pkg, payee, NOX, amount, ek.now() + ek.DAY, refund_to)
    oid = e.orderId(t)
    with boa.env.prank(buyer):
        nox.transfer(e.depositAddress(oid), amount)
    e.fundFrom(t, amount)
    assert nox.balanceOf(e.address) == amount and e.held() == amount
    with boa.env.prank(payee):
        e.deliver(t, pkg.key)
    boa.env.time_travel(seconds=ek.DISPUTE_WINDOW + 1)
    e.release(t)
    assert withdrawn(k, e, payee, "withdrawCredit") == amount - amount // 10
    assert nox.balanceOf(e.address) == e.total_credit() + e.held() + e.pooled()

    q = deploy_plan._at("NoxProofBounty", at["NoxProofBounty"])
    reward, fee = 3 * 10**18, q.juryFee()
    now = boa.env.evm.patch.timestamp
    with boa.env.prank(buyer):
        nox.approve(q.address, reward + fee)
        q.post(keccak(b"statement"), reward, now + 86400, now + 2 * 86400)
    boa.env.time_travel(seconds=2 * 86400)
    bid = bounty_id(q.address, buyer, 0)
    assert q.judge(bid) == b"\x00" * 32
    assert withdrawn(k, q, buyer, "withdrawCredit") == reward + fee
    assert nox.balanceOf(q.address) == q.totalCredit() + q.held() == 0
    assert nox.totalSupply() == supply

    lr = deploy_plan._at("NoxListingRegistry", at["NoxListingRegistry"])
    pa = deploy_plan._at("NoxProofAnchor", at["NoxProofAnchor"])
    op = k.ops[0].public_key.to_checksum_address()
    key, app = b"\x7e" * 32, keccak(b"org.nonos.fork")
    lid = lr.listingIdOf(key, app)
    rid, h, root = keccak(b"fork release"), keccak(b"fork release hash"), keccak(b"fork root")
    with boa.env.prank(op):
        assert lr.publish(key, app, rid, h, mid, "https://example.org/fork.json") == lid
        pa.anchor(root, 1, lid)
    assert tuple(lr.releaseOf(lid, rid))[:2] == (h, mid) and pa.anchoredAt(root, 1, lid) != 0
    with boa.env.prank(op):
        lr.withdraw(lid, rid)
    assert lr.releaseOf(lid, rid)[3] is True
    assert nox.balanceOf(lr.address) == nox.balanceOf(pa.address) == 0
    assert nox.totalSupply() == supply
