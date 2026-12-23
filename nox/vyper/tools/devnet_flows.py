#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Every flow of the Vyper set, end to end on one local anvil node.

The node is the devnet of tools/devnet.py at block 26,578,595, chain 31337,
hardfork osaka: a plain node that tools/devnet.py copies mainnet $NOX into,
or a fork of mainnet, so the token is the live $NOX and P256VERIFY is the
precompile of the node itself:

  anvil --port 8545 --chain-id 31337 --hardfork osaka \\
      --number 26578595 --timestamp 1796649587
  python3 -I nox/vyper/tools/devnet_flows.py http://127.0.0.1:8545 [--out FILE]

Every transaction goes to that node at 127.0.0.1 and nowhere else. The
thirteen contracts are deployed as deploy_plan.plan() plans them, with two
genesis images: the image of the software machines, and the PCR state of
one swtpm (tools/devnet_tpm.py), the TPM of this run. Then, in order:

 1. 27 machines register on quotes signed by software P-256 keys, and a
    fake registers the endorsement key hash of the TPM under a software
    key; the TPM itself is refused, its key being taken.
 2. Anyone challenges the fake. Five drawn jurors each check its
    endorsement certificate and make a credential to the key; no TPM
    answers for the fake, so the verdict is not genuine, the fake is
    slashed, half its bond to the challenger, and the key moves to a
    fresh machine id.
 3. The TPM registers under that id on a quote the TPM made, and is
    challenged in turn: it answers TPM2_ActivateCredential for each
    juror, and the verdict clears it.
 4. A paid listing is bought and the seller withdraws the price less
    the fee.
 5. An escrowed listing is bought three times: confirmed by the buyer;
    contested and upheld by a jury; contested and refused by a jury,
    which refunds the buyer and slashes the machine.
 6. A proof bounty is posted, claimed by two machines and won by the
    first on a jury verdict; a sealed bounty has its vault key wrapped
    to the five drawn jurors, each of which opens its own wrap before
    it votes.
 7. A release is anchored, three machines attest its digest, and after
    the window it counts as reproduced: the TPM machine, its PCRs
    extended, attests again under it. A listing release is published,
    its proof root anchored, and the release withdrawn.
 8. The daily audit opens with no fee on the machine the epoch seed
    draws, and a jury clears it.
 9. A pay-per-use channel is opened, a signed voucher settled, and the
    channel closed after its expiry.
10. A machine asks to exit and withdraws its bond after the delay; a
    machine claims its share of the slashed bonds.

After every flow the books are checked: the bond is solvent, each
contract holds what its ledger says, and the supply of $NOX fell by
exactly what the contracts burned. A software machine has no TPM to ask,
so a juror of the audit clears one without a credential; the two TPM
challenges of flows 2 and 3 are judged by real credentials only."""

import argparse
import hashlib
import json
import os
import sys
import tempfile

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric import x25519
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305
from eth_abi import decode, encode
from eth_utils import keccak

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import block_header  # noqa: E402
import deploy_plan  # noqa: E402
import devnet as d  # noqa: E402
import devnet_tpm as dt  # noqa: E402
from devnet import BOND, CHAIN, E18, STAKE, TAG, calldata  # noqa: E402
from devnet_world import (ACTIVE, CLOSED, DAY, DEAD, FEE, REST, SLASHED, SOFTWARE, SYSTEM, ZERO,  # noqa: E402
                          Machine, World, challenge, deploy, drawn, image_id, image_of, judged, juror_paid,
                          jury_of, person, quoted, register, registration, tpm_jury, verdict, warm, withdrawn)

PAID, ESCROWED = 1, 3
ORDER_PAID, ORDER_REFUNDED = 3, 4
SEALED = keccak(b"Sealed(bytes32,bytes32,bytes32[5],bytes32[5],bytes,bytes,bytes,bytes,bytes)")
AUDITED = keccak(b"Audited(uint256,bytes32,address)")
ANCHORED = keccak(b"Anchored(bytes32,address,bytes32,bytes32,bytes32)")
RELEASE_TAG = keccak(b"NONOS.nox.release.v1")
VAULT_TAG = keccak(b"NONOS.nox.vault.v1")
VAULT_WRAP_TAG = b"NONOS.nox.vault.wrap.v1"
BOUNTY_TAG = keccak(b"NONOS.nox.proof.bounty.v1")
COMMIT_TAG = keccak(b"NONOS.nox.proof.commit.v1")


def flow_fake(w, tpm, fake, real):
    """Flows 1 and 2: the key of the TPM taken by a fake, and freed."""
    first = keccak(encode(["bytes32", "bytes32"], [TAG["machine"], tpm.ek_hash]))
    if fake.mid != first:
        raise SystemExit("the fake is not under the first id of the key")
    w.pay(real.operator, BOND)
    w.approve(real.operator, "NoxMachineBond", BOND)
    why = w.refused(real.operator, "NoxMachineBond", registration(w, real)[1])
    if not why or "already registered" not in why:
        raise SystemExit(f"the TPM was not refused while the fake holds its key: {why}")
    who = person("challenger")
    jid = challenge(w, who, fake.mid)
    # The fake shows the public key and certificate of the TPM, which are
    # public, and its own attestation key. It has no TPM to answer with;
    # handed the credential, the TPM itself refuses it: the name in it is
    # not the name of a key it holds.
    shown = {"ek_area": tpm.ek_area, "ek_pem": tpm.ek_pem, "ek_cert": tpm.ek_cert, "issuer": tpm.issuer,
             "ak_area": dt.ak_area(fake.x, fake.y)}
    votes, reasons = tpm_jury(w, jid, fake.mid, shown, tpm.activate, tpm.root)
    if votes != [dt.NOT_GENUINE] * 5 or set(reasons) != {"silent"}:
        raise SystemExit(f"the fake was not refused by every juror: {votes} {reasons}")
    if w.machine(fake.mid)[3] != SLASHED:
        raise SystemExit("the fake was not slashed")
    got = withdrawn(w, who, "NoxMachineBond")
    fresh = w.one("NoxMachineBond", "machineIdOf(bytes32)", ["bytes32"], [tpm.ek_hash], "bytes32")
    if got != BOND // 2 or fresh != keccak(encode(["bytes32", "bytes32", "uint256"], [TAG["machine"], tpm.ek_hash, 1])):
        raise SystemExit(f"challenger got {got}; the key is under {fresh.hex()}")
    w.facts.update({"fake machine": fake.mid.hex(), "fake verdict": "not genuine: " + ", ".join(reasons),
                    "challenger paid": str(got), "fresh id": fresh.hex()})
    print(f"flow 2: fake {fake.mid.hex()[:16]} slashed, challenger paid {got // E18} NOX, key under a fresh id")
    return fresh


def flow_tpm(w, tpm, real, fresh):
    """Flow 3: the TPM registers on its own quote and is cleared."""
    mid, data = registration(w, real)
    w.send(real.operator, "NoxMachineBond", data, "register tpm")
    w.send(real.operator, "NoxProofBounty", calldata("setSealKey(bytes32,bytes32)", mid, real.seal_pk), "seal key")
    real.mid, w.by_id[mid] = mid, real
    w.known.update((real.operator, real.owner))
    if mid != fresh or not w.one("NoxMachineBond", "isActive(bytes32)", ["bytes32"], [mid], "bool"):
        raise SystemExit("the TPM is not active under the fresh id")
    warm(w, [real])
    who = person("second challenger")
    jid = challenge(w, who, mid)
    shown = {"ek_area": tpm.ek_area, "ek_pem": tpm.ek_pem, "ek_cert": tpm.ek_cert, "issuer": tpm.issuer,
             "ak_area": tpm.ak_area}
    votes, reasons = tpm_jury(w, jid, mid, shown, tpm.activate, tpm.root)
    m = w.machine(mid)
    if votes != [dt.GENUINE] * 5 or m[3] != ACTIVE or m[9] != BOND:
        raise SystemExit(f"the TPM was not cleared: {votes} {reasons} {m}")
    if w.balance(who) != 0 or w.one("NoxTpmChallenge", "challengeCount(bytes32)", ["bytes32"], [mid]) != 1:
        raise SystemExit("the fee of the second challenge was not spent")
    share = juror_paid(w, "NoxTpmChallenge")
    w.facts.update({"tpm machine": mid.hex(), "tpm verdict": "genuine: " + ", ".join(reasons),
                    "tpm juror withdrew": str(share)})
    print(f"flow 3: TPM machine {mid.hex()[:16]} registered on its own quote and cleared by five credentials")


def listed(w, m, model, price, payout, content):
    """A listing of `m` under a statement its operator signs."""
    work, mach = w.at["NoxWorkSettlement"], w.machine(m.mid)
    listing = (1, model, d.UNIT_INSTALL, price, payout, content, ZERO, STAKE, ZERO)
    lid = keccak(encode(["bytes32", "uint256", "address", "bytes32", "bytes32", "bytes32"],
                        [TAG["listing"], CHAIN, work, m.mid, content, ZERO]))
    st = (m.mid, 1, lid, 0, keccak(encode([d.LISTING_T], [listing])), mach[8], mach[2] - 1)
    sig = d.eip712(m.op, "NONOS Bond", w.at["NoxMachineBond"],
                   keccak(encode(["bytes32", d.STATEMENT_T], [d.STATEMENT_TYPEHASH, st])))
    w.send(m.owner, work, calldata(f"list({d.LISTING_T},{d.STATEMENT_T},bytes)", listing, st, sig), "list")
    return lid


def bought(w, buyer, lid, price, sig):
    w.pay(buyer, price)
    w.approve(buyer, "NoxWorkSettlement", price)
    rc = w.send(buyer, "NoxWorkSettlement", calldata(sig, lid, price), "buy")
    log = [g for g in rc["logs"] if g["topics"][0] == "0x" + d.PURCHASED.hex()][0]
    return bytes.fromhex(log["topics"][1][2:])


def order_state(w, oid):
    return w.read("NoxWorkSettlement", "orderOf(bytes32)", ["bytes32"], [oid],
                  ["bytes32", "address", "uint64", "uint8", "uint256"])[3]


def flow_paid(w, m):
    """Flow 4: a paid listing bought, the seller paid less the fee."""
    seller, buyer, price = person("seller"), person("buyer"), 25 * E18 + 3
    w.known.add(seller)
    lid = listed(w, m, PAID, price, seller, keccak(b"flows paid package"))
    oid = bought(w, buyer, lid, price, "buy(bytes32,uint256)")
    got = withdrawn(w, seller, "NoxWorkSettlement", "withdraw_credit(address)")
    if got != price - price // 10 or order_state(w, oid) != ORDER_PAID:
        raise SystemExit(f"the seller got {got} of {price}")
    w.facts["paid order"] = oid.hex()
    print(f"flow 4: order {oid.hex()[:16]} paid, seller withdrew {got} wei of {price}")


def flow_escrow(w, m):
    """Flow 5: three escrowed orders: confirmed, upheld, refused."""
    seller, buyer, price = person("escrow seller"), person("escrow buyer"), 40 * E18
    w.known.add(seller)
    lid = listed(w, m, ESCROWED, price, seller, keccak(b"flows escrowed package"))
    first = bought(w, buyer, lid, price, "buyEscrowed(bytes32,uint256)")
    w.send(buyer, "NoxWorkSettlement", calldata("confirm(bytes32)", first), "confirm")
    states = [order_state(w, first)]
    for holds in (1, 0):
        oid = bought(w, buyer, lid, price, "buyEscrowed(bytes32,uint256)")
        w.pay(buyer, FEE)
        w.approve(buyer, "NoxWorkSettlement", FEE)
        jid = jury_of(w.send(buyer, "NoxWorkSettlement", calldata("contest(bytes32)", oid), "contest"))
        judged(w, jid, lambda juror, i: holds)
        states.append(order_state(w, oid))
    slashed = w.machine(m.mid)[3] == SLASHED
    paid = withdrawn(w, seller, "NoxWorkSettlement", "withdraw_credit(address)")
    back = withdrawn(w, buyer, "NoxWorkSettlement", "withdraw_credit(address)")
    prize = withdrawn(w, buyer, "NoxMachineBond")
    if states != [ORDER_PAID, ORDER_PAID, ORDER_REFUNDED] or not slashed:
        raise SystemExit(f"escrowed orders ended {states}, machine slashed {slashed}")
    if (paid, back, prize) != (2 * (price - price // 10), price, BOND // 2):
        raise SystemExit(f"seller {paid}, buyer refund {back}, buyer prize {prize}")
    w.facts["escrow orders"] = "confirmed, upheld by a jury, refused by a jury"
    print(f"flow 5: one order confirmed, one upheld, one refunded with machine {m.mid.hex()[:16]} slashed")


def bounty_id(w, poster):
    nonce = w.one("NoxProofBounty", "postNonce(address)", ["address"], [poster])
    return keccak(encode(["bytes32", "uint256", "address", "address", "uint256"],
                         [BOUNTY_TAG, CHAIN, w.at["NoxProofBounty"], poster, nonce]))


def claims(w, bid, claimants, commit_end, reveal_end):
    """Each claimant commits a proof hash, then reveals it; the bounty is
    judged at its reveal end. The panel opened."""
    made = []
    for m in claimants:
        ph, salt = keccak(b"flows proof " + m.mid), keccak(b"flows proof salt " + m.mid)
        commit = keccak(encode(["bytes32"] * 5, [COMMIT_TAG, bid, m.mid, ph, salt]))
        w.send(m.operator, "NoxProofBounty", calldata("commit(bytes32,bytes32,bytes32)", bid, m.mid, commit), "claim")
        made.append((m, ph, salt))
    w.until(commit_end)
    for m, ph, salt in made:
        w.send(m.operator, "NoxProofBounty",
               calldata("reveal(bytes32,bytes32,bytes32,bytes32)", bid, m.mid, ph, salt), "reveal claim")
    w.until(reveal_end)
    return jury_of(w.send(person("keeper"), "NoxProofBounty", calldata("judge(bytes32)", bid), "judge"))


def posted(w, poster, sig, statement, reward):
    now = w.node.clock + d.BLOCK_S
    ends = (now + DAY, now + 2 * DAY)
    w.send(poster, "NoxProofBounty", calldata(sig, statement, reward, *ends), "post")
    return ends


def wrap(eph, juror_pk, bid, pid, vault_key):
    """nonos_nox_chunks vault_wrap.rs: eph_pk, then ChaCha20-Poly1305 of the
    vault key under keccak256(tag, X25519 shared, eph_pk, juror_pk), nonce
    zero, the bounty and the panel as associated data. 80 bytes."""
    eph_pk = eph.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw)
    shared = eph.exchange(x25519.X25519PublicKey.from_public_bytes(juror_pk))
    key = keccak(VAULT_WRAP_TAG + shared + eph_pk + juror_pk)
    return eph_pk + ChaCha20Poly1305(key).encrypt(b"\x00" * 12, vault_key, bid + pid)


def unwrap(m, bid, pid, wrapped):
    """The vault key a juror opens with its seal key, or None."""
    eph_pk, body = wrapped[:32], wrapped[32:]
    shared = m.seal.exchange(x25519.X25519PublicKey.from_public_bytes(eph_pk))
    key = keccak(VAULT_WRAP_TAG + shared + eph_pk + m.seal_pk)
    try:
        return ChaCha20Poly1305(key).decrypt(b"\x00" * 12, body, bid + pid)
    except Exception:
        return None


def flow_bounty(w, claimants):
    """Flow 6: an open bounty won on a verdict, and a sealed one whose
    jurors open the vault key before they vote."""
    poster, reward = person("poster"), 30 * E18
    w.pay(poster, 2 * (reward + FEE))
    w.approve(poster, "NoxProofBounty", 2 * (reward + FEE))
    bid = bounty_id(w, poster)
    ends = posted(w, poster, "post(bytes32,uint256,uint64,uint64)", keccak(b"flows statement"), reward)
    jid = claims(w, bid, claimants, *ends)
    seated = drawn(w, jid)
    if {m.mid for m in claimants} & set(seated["jurors"]):
        raise SystemExit("a claimant sits on its own jury")
    verdict(w, jid, seated, lambda juror, i: 1)
    winner = claimants[0].owner
    got = withdrawn(w, winner, "NoxProofBounty")
    if got != reward:
        raise SystemExit(f"the first claimant got {got}, not the reward")

    sealed = bounty_id(w, poster)
    vault_key, vault_hash = keccak(b"flows vault key"), keccak(b"flows hidden tests")
    commit = keccak(encode(["bytes32"] * 4, [VAULT_TAG, sealed, vault_hash, vault_key]))
    ends = posted(w, poster, "postSealed(bytes32,uint256,uint64,uint64)", commit, reward)
    jid = claims(w, sealed, claimants, *ends)
    seated = drawn(w, jid)
    wraps = [wrap(x25519.X25519PrivateKey.from_private_bytes(keccak(b"flows eph" + mid)),
                  w.by_id[mid].seal_pk, sealed, jid, vault_key) for mid in seated["jurors"]]
    rc = w.send(poster, "NoxProofBounty",
                calldata("seal(bytes32,bytes32,(bytes,bytes,bytes,bytes,bytes))", sealed, jid, tuple(wraps)), "seal")
    log = [g for g in rc["logs"] if g["topics"][0] == "0x" + SEALED.hex()][0]
    onchain = decode(["bytes32[5]", "bytes32[5]"] + ["bytes"] * 5, bytes.fromhex(log["data"][2:]))[2:]
    opened = []

    def vote_of(juror, i):
        key = unwrap(juror, sealed, jid, onchain[i])
        ok = key is not None and keccak(encode(["bytes32"] * 4, [VAULT_TAG, sealed, vault_hash, key])) == commit
        opened.append(ok)
        return 1 if ok else 1 << 7

    verdict(w, jid, seated, vote_of)
    got2 = withdrawn(w, winner, "NoxProofBounty")
    stranger = unwrap(claimants[0], sealed, jid, onchain[0])
    if opened != [True] * 5 or got2 != reward or stranger is not None:
        raise SystemExit(f"sealed bounty: opened {opened}, winner got {got2}, a stranger opened {stranger}")
    share = juror_paid(w, "NoxProofBounty")
    w.facts.update({"bounty": bid.hex(), "sealed bounty": sealed.hex(), "wraps opened": "5 of 5",
                    "bounty juror withdrew": str(share)})
    print(f"flow 6: bounty {bid.hex()[:16]} won; sealed bounty {sealed.hex()[:16]} won, five wraps opened")


def release_id(w, image):
    return keccak(encode(["bytes32"] * 3, [RELEASE_TAG, image_id(image), w.rset]))


def flow_release(w, tpm, real, attesters):
    """Flow 7: a release anchored, attested, reproduced, and attested to
    by the TPM machine; a listing release published and withdrawn."""
    publisher = person("publisher")
    tpm.extend(8, hashlib.sha256(b"flows release 0.9.4").digest())
    image = image_of(tpm.quote(ZERO)[0])
    rid = release_id(w, image)
    rc = w.send(publisher, "NoxReleaseRegistry",
                calldata("publish(bytes32,bytes32,bytes32)", keccak(b"flows source"), keccak(b"flows recipe"), rid),
                "publish")
    aid = bytes.fromhex([g for g in rc["logs"] if g["topics"][0] == "0x" + ANCHORED.hex()][0]["topics"][1][2:])
    for m in attesters:
        w.send(m.operator, "NoxReleaseRegistry", calldata("attest(bytes32,bytes32,bytes32)", aid, m.mid, rid), "attest")
    args = (["bytes32", "bytes32"], [aid, rid], "bool")
    early = w.one("NoxReleaseRegistry", "reproduced(bytes32,bytes32)", *args)
    w.until(w.node.clock + 7 * DAY + d.BLOCK_S)
    w.mine(1)
    late = w.one("NoxReleaseRegistry", "reproduced(bytes32,bytes32)", *args)
    for m in attesters:
        w.send(person("keeper"), "NoxReleaseRegistry", calldata("releaseLock(bytes32,bytes32)", aid, m.mid), "unlock")
    real.image = image
    ref, posture, q, r, s = quoted(w, real, real.mid)
    w.send(real.operator, "NoxMachineBond",
           calldata(f"reattest(bytes32,bytes32,bytes32,uint64,{d.POSTURE_T},bytes,bytes32,bytes32)",
                    real.mid, image_id(image), aid, ref, posture, q, r, s), "reattest")
    m = w.machine(real.mid)
    if early or not late or m[8] != rid or m[2] != 2:
        raise SystemExit(f"release: reproduced early {early}, late {late}, machine release {m[8].hex()}")

    key, app, lrid, lhash, root = b"\x7e" * 32, keccak(b"org.nonos.flows"), keccak(b"flows listing release"), \
        keccak(b"flows listing release hash"), keccak(b"flows proof root")
    lid = w.one("NoxListingRegistry", "listingIdOf(bytes32,bytes32)", ["bytes32", "bytes32"], [key, app], "bytes32")
    w.send(real.operator, "NoxListingRegistry",
           calldata("publish(bytes32,bytes32,bytes32,bytes32,bytes32,string)", key, app, lrid, lhash, real.mid,
                    "https://example.org/flows.json"), "publish listing release")
    w.send(real.operator, "NoxProofAnchor", calldata("anchor(bytes32,uint8,bytes32)", root, 1, lid), "anchor")
    at = w.one("NoxProofAnchor", "anchoredAt(bytes32,uint8,bytes32)", ["bytes32", "uint8", "bytes32"], [root, 1, lid],
               "uint64")
    w.send(real.operator, "NoxListingRegistry", calldata("withdraw(bytes32,bytes32)", lid, lrid), "withdraw release")
    rel = w.read("NoxListingRegistry", "releaseOf(bytes32,bytes32)", ["bytes32", "bytes32"], [lid, lrid],
                 ["bytes32", "bytes32", "uint64", "bool"])
    if at == 0 or rel[:2] != (lhash, real.mid) or not rel[3]:
        raise SystemExit(f"listing release {rel}, anchored at {at}")
    w.facts.update({"anchor": aid.hex(), "release": rid.hex()})
    print(f"flow 7: release {rid.hex()[:16]} reproduced by three machines; the TPM machine attested under it")


def flow_audit(w, tpm, real):
    """Flow 8: the audit of an epoch, on the machine the mix of its first
    block draws, proved by the header of that block."""
    w.next_epoch()
    auditor = person("auditor")
    hd = block_header.fetch(w.node.url, w.block())
    rc = w.send(auditor, "NoxTpmChallenge", calldata("audit(bytes)", hd), "audit")
    log = [g for g in rc["logs"] if g["topics"][0] == "0x" + AUDITED.hex()][0]
    epoch, mid = int(log["topics"][1], 16), bytes.fromhex(log["topics"][2][2:])
    again = w.refused(auditor, "NoxTpmChallenge", calldata("audit(bytes)", hd))
    jid = jury_of(rc)
    if mid == real.mid:
        shown = {"ek_area": tpm.ek_area, "ek_pem": tpm.ek_pem, "ek_cert": tpm.ek_cert, "issuer": tpm.issuer,
                 "ak_area": tpm.ak_area}
        votes, how = tpm_jury(w, jid, mid, shown, tpm.activate, tpm.root)[0], "five credentials"
    else:
        votes, how = judged(w, jid, lambda juror, i: dt.GENUINE), "a software machine, cleared with no credential"
    m = w.machine(mid)
    if votes != [dt.GENUINE] * 5 or m[3] != ACTIVE or not again or "audited" not in again:
        raise SystemExit(f"audit: votes {votes}, machine status {m[3]}, second audit {again}")
    w.facts.update({"audit epoch": str(epoch), "audited machine": mid.hex(), "audit": how})
    print(f"flow 8: epoch {epoch} audited machine {mid.hex()[:16]} ({how}); a second audit is refused")


def flow_channel(w):
    """Flow 9: a channel opened, a voucher settled, the channel closed."""
    work, payer, payee = w.at["NoxWorkSettlement"], d.METER_KEY.public_key.to_checksum_address(), person("payee")
    w.known.add(payee)
    deposit, used, expiry = 100 * E18, 7 * E18, w.node.clock + 30 * DAY
    w.pay(payer, deposit)
    w.approve(payer, "NoxWorkSettlement", deposit)
    nonce = w.one(work, "openNonce(address)", ["address"], [payer], "uint64")
    rc = w.send(payer, work, calldata("open(address,bytes32,uint256,uint64,address)", payee, d.METER_LISTING, deposit,
                                      expiry, payer), "open channel")
    cid = bytes.fromhex([g for g in rc["logs"] if g["topics"][0] == "0x" + d.CHANNEL_OPENED.hex()][0]["topics"][1][2:])
    want = keccak(encode(["bytes32", "uint256", "address", "address", "address", "bytes32", "uint64"],
                         [TAG["channel"], CHAIN, work, payer, payee, d.METER_LISTING, nonce]))
    v = (cid, payer, payee, d.METER_LISTING, d.UNIT_SECOND, used, 1, expiry, ZERO)
    sig = d.eip712(d.METER_KEY, "NONOS Settlement", work,
                   keccak(encode(["bytes32"] + d.split(d.VOUCHER_T[1:-1]), [d.VOUCHER_TYPEHASH] + list(v))))
    w.send(person("keeper"), work, calldata(f"settle({d.VOUCHER_T}[],bytes[])", [v], [sig]), "settle")
    w.until(expiry + DAY)
    w.send(person("keeper"), work, calldata("close(bytes32)", cid), "close channel")
    earned = withdrawn(w, payee, work, "withdraw_credit(address)")
    back = withdrawn(w, payer, work, "withdraw_credit(address)")
    if cid != want or earned != used - used // 10 or back != deposit - used:
        raise SystemExit(f"channel {cid.hex()}: payee {earned}, payer back {back}")
    w.facts["channel"] = cid.hex()
    print(f"flow 9: channel {cid.hex()[:16]} settled {used // E18} NOX, payee withdrew {earned}, payer {back}")


def flow_exit(w, leaver, earner):
    """Flow 10: a bond withdrawn after the exit delay, and the share of
    the slashed bonds a machine that stayed has earned."""
    w.send(leaver.owner, "NoxMachineBond", calldata("requestExit(bytes32)", leaver.mid), "request exit")
    early = w.refused(leaver.owner, "NoxMachineBond", calldata("withdrawBond(bytes32)", leaver.mid))
    w.until(w.machine(leaver.mid)[4])
    before = w.balance(leaver.owner)
    w.send(leaver.owner, "NoxMachineBond", calldata("withdrawBond(bytes32)", leaver.mid), "withdraw bond")
    w.send(leaver.owner, "NoxMachineBond", calldata("withdrawCredit(address)", leaver.owner), "withdraw credit")
    out = w.balance(leaver.owner) - before
    w.send(earner.owner, "NoxMachineBond", calldata("claimRewards(bytes32)", earner.mid), "claim rewards")
    earned = withdrawn(w, earner.owner, "NoxMachineBond")
    if not early or "exit pending" not in early or w.machine(leaver.mid)[3] != CLOSED or out < BOND or earned == 0:
        raise SystemExit(f"exit: early {early}, out {out}, rewards {earned}")
    w.facts.update({"exit paid": str(out), "rewards claimed": str(earned)})
    print(f"flow 10: machine {leaver.mid.hex()[:16]} left with {out} wei; a machine that stayed claimed {earned} wei")


def run(url, out=None):
    if not url.startswith("http://127.0.0.1:"):
        raise SystemExit("only a local node at 127.0.0.1")
    if dt.missing():
        raise SystemExit("not on PATH: " + ", ".join(dt.missing()))
    node = d.Node(url)
    d.fresh(node)
    node("anvil_autoImpersonateAccount", True)
    for a in SYSTEM:
        node("anvil_setCode", a, "0x")
    with tempfile.TemporaryDirectory(prefix="nox-flows-") as work:
        tpm = dt.Tpm(work, "tpm")
        try:
            for pcr in range(8):
                tpm.extend(pcr, hashlib.sha256(b"flows boot %d" % pcr).digest())
            tpm_image = image_of(tpm.quote(ZERO)[0])
            at, checks = deploy(node, tpm_image)
            w = World(node, at, deploy_plan.release_set([c.hex() for c in d.CAPSULES]), work)
            soft = image_of(d.quote(ZERO, d.DIGEST))
            machines = [Machine(f"machine {i}", soft) for i in range(SOFTWARE)]
            fake = Machine("fake", soft, ek=tpm.ek_hash)
            real = Machine("tpm", tpm_image, tpm=tpm)
            w.books("deployment")
            for m in machines + [fake]:
                register(w, m)
            warm(w, machines + [fake])
            w.next_epoch()
            w.books("flow 1")
            print(f"flow 1: {checks} deployment checks; {SOFTWARE} machines and a fake registered and warmed")
            fresh = flow_fake(w, tpm, fake, real)
            w.books("flow 2")
            flow_tpm(w, tpm, real, fresh)
            w.books("flow 3")
            flow_paid(w, machines[0])
            w.books("flow 4")
            flow_escrow(w, machines[1])
            w.books("flow 5")
            flow_bounty(w, machines[2:4])
            w.books("flow 6")
            flow_release(w, tpm, real, machines[4:7])
            w.books("flow 7")
            flow_audit(w, tpm, real)
            w.books("flow 8")
            flow_channel(w)
            w.books("flow 9")
            flow_exit(w, machines[7], machines[8])
            w.books("flow 10")
        finally:
            tpm.close()
    # Two TPM challenges and two bounties each burned the rest of a fee;
    # the two contested orders each sent theirs to the dead address.
    if w.burned() != 4 * REST or w.balance(DEAD) - w.dead != 2 * REST:
        raise SystemExit(f"burned {w.burned()}, sent to the dead address {w.balance(DEAD) - w.dead}")
    w.facts.update({"blocks": str(w.block() - d.FORK_BLOCK), "supply before": str(w.supply),
                    "supply after": str(w.supply_now())})
    if out:
        with open(out, "w") as f:
            json.dump(w.facts, f, indent=1, sort_keys=True)
            f.write("\n")
    print(f"done: ten flows in {w.facts['blocks']} blocks, every book checked after each")
    return w.facts


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("url", help="the local anvil node, http://127.0.0.1:PORT")
    ap.add_argument("--out", help="a file the facts of the run are written to, as JSON")
    a = ap.parse_args()
    run(a.url, a.out)


if __name__ == "__main__":
    main()
