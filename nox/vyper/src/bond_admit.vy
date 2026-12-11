# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Registering a machine, and attesting it again
@notice One TPM, one machine: the machine id is the hash of its endorsement key,
        its attestation key must be enrolled under one of the roots fixed at
        deployment, and its quote must answer a fresh challenge bound to a
        recent block, this chain, this bond, the machine and its operator,
        folded with the capsule registry root and the DMA posture as a NØNOS
        kernel folds them, while running a release the registry reports
        reproduced. The bond
        must reach the minimum and stay under the cap.
"""

uses: (bond_state, nox_flow)
import bond_state
import bond_tpm
import bond_blake3
import nox_flow

MACHINE_TAG: constant(bytes32) = keccak256("NONOS.nox.machine.v1")
ENROL_TAG: constant(bytes32) = keccak256("NONOS.nox.enrol.v1")
QUOTE_TAG: constant(bytes32) = keccak256("NONOS.nox.quote.v1")
MAX_PROOF: constant(uint256) = 32

# the domain separator of binding.rs, before the challenge, root and posture.
BIND_CONTEXT: constant(Bytes[20]) = b"nonos.attest.bind.v3"

struct Posture:
    registryRoot: bytes32
    dmaVendor: uint8
    dmaEnforcing: bool
    unconfinedGrants: uint32
    identityDevices: uint32

event PostureAttested:
    machineId: indexed(bytes32)
    attestation: uint32
    registryRoot: bytes32
    dmaVendor: uint8
    dmaEnforcing: bool
    unconfinedGrants: uint32
    identityDevices: uint32

struct Registration:
    ekHash: bytes32
    akX: bytes32
    akY: bytes32
    operator: address
    owner: address
    release: bytes32
    anchorId: bytes32
    refBlock: uint64

event Registered:
    machineId: indexed(bytes32)
    operator: indexed(address)
    owner: indexed(address)
    release: bytes32
    bond: uint256

event Reattested:
    machineId: indexed(bytes32)
    attestation: uint32
    release: bytes32


@internal
@view
def _challenge(mid: bytes32, operator: address, ref_block: uint64) -> bytes32:
    """The expected extraData of the quote. The reference block must be one of
    the last 256, so a quote cannot be prepared long before it is used."""
    ref: uint256 = convert(ref_block, uint256)
    assert ref < block.number and ref + 256 >= block.number, "stale ref block"
    return sha256(abi_encode(QUOTE_TAG, chain.id, self, mid, operator, ref_block, blockhash(ref)))


@internal
@view
def _enrolled(r: Registration, proof: DynArray[bytes32, MAX_PROOF]) -> bool:
    """The leaf of the attestation key, folded up its proof in sorted pairs as
    The MerkleProof of OpenZeppelin does, reaches an enrolment root."""
    h: bytes32 = keccak256(keccak256(abi_encode(ENROL_TAG, r.ekHash, r.akX, r.akY)))
    for p: bytes32 in proof:
        if convert(h, uint256) < convert(p, uint256):
            h = keccak256(concat(h, p))
        else:
            h = keccak256(concat(p, h))
    return h != empty(bytes32) and h in bond_state.enrolRoots


@internal
@pure
def _bound(challenge: bytes32, p: Posture) -> bytes32:
    """The qualifyingData a NØNOS kernel hands its TPM: BLAKE3 over the
    context, the challenge, the capsule registry root and the DMA posture,
    exactly as src/security/attest_doc/binding.rs folds it."""
    e: uint8 = 0
    if p.dmaEnforcing:
        e = 1
    return bond_blake3._hash(concat(BIND_CONTEXT, challenge, p.registryRoot,
                                    convert(p.dmaVendor, bytes1), convert(e, bytes1),
                                    convert(p.unconfinedGrants, bytes4),
                                    convert(p.identityDevices, bytes4)))


@internal
@view
def _quote(mid: bytes32, ak_x: bytes32, ak_y: bytes32, operator: address, release: bytes32,
           anchor: bytes32, ref_block: uint64, p: Posture, q: Bytes[256], r: bytes32, s: bytes32):
    assert bond_state._accepted(anchor, release), "release not live"
    # Device DMA is confined only with a remapping unit present and
    # enforcing and no grant left unconfined (the definition of the kernel,
    # docs/security/capsule-isolation-drivers-the-broker.md).
    assert p.dmaVendor != 0 and p.dmaEnforcing and p.unconfinedGrants == 0, "dma not confined"
    extra: bytes32 = self._bound(self._challenge(mid, operator, ref_block), p)
    bond_tpm._check(ak_x, ak_y, release, extra, q, r, s)


@internal
def _posture(mid: bytes32, n: uint32, p: Posture):
    """Recorded for buyers and juries. The DMA confinement is judged before
    this; the capsule registry root is a digest of what was running at the
    quote, pids included, so it differs between machines on one release and
    is checked against the attestation document of the machine, not here."""
    log PostureAttested(machineId=mid, attestation=n, registryRoot=p.registryRoot,
                        dmaVendor=p.dmaVendor, dmaEnforcing=p.dmaEnforcing,
                        unconfinedGrants=p.unconfinedGrants, identityDevices=p.identityDevices)


@external
@nonreentrant
def register(r: Registration, posture: Posture, quote: Bytes[256], sigR: bytes32, sigS: bytes32,
             enrolProof: DynArray[bytes32, MAX_PROOF], amount: uint256) -> bytes32:
    assert r.operator != empty(address) and r.owner != empty(address), "zero address"
    mid: bytes32 = keccak256(abi_encode(MACHINE_TAG, r.ekHash))
    assert bond_state.machines[mid].status == bond_state.UNREGISTERED, "already registered"
    assert self._enrolled(r, enrolProof), "not enrolled"
    assert amount >= bond_state.minBond, "bond too small"
    bond_state._within_cap(amount)
    self._quote(mid, r.akX, r.akY, r.operator, r.release, r.anchorId, r.refBlock, posture, quote,
                sigR, sigS)
    bond_state.slots += 1
    slot: uint32 = bond_state.slots
    bond_state.machines[mid] = bond_state.Machine(
        operator=r.operator, slot=slot, attestations=1, status=bond_state.ACTIVE, exitAt=0,
        owner=r.owner, akX=r.akX, akY=r.akY, release=r.release, bond=amount, locked=0, rewardDebt=0)
    bond_state.machineAtSlot[slot] = mid
    bond_state.attestedRelease[mid][0] = r.release
    bond_state.anchorOf[mid][0] = r.anchorId
    bond_state.totalBonded += amount
    bond_state._weigh_in(mid, amount)
    bond_state._rebase(mid)
    nox_flow.pull(msg.sender, amount)
    log Registered(machineId=mid, operator=r.operator, owner=r.owner, release=r.release, bond=amount)
    self._posture(mid, 0, posture)
    return mid


@external
def reattest(machineId: bytes32, release: bytes32, anchorId: bytes32, refBlock: uint64,
             posture: Posture, quote: Bytes[256], sigR: bytes32, sigS: bytes32):
    m: bond_state.Machine = bond_state._machine(machineId)
    assert msg.sender == m.operator, "not operator"
    assert m.status == bond_state.ACTIVE, "not active"
    self._quote(machineId, m.akX, m.akY, m.operator, release, anchorId, refBlock, posture, quote,
                sigR, sigS)
    n: uint32 = m.attestations
    bond_state.machines[machineId].attestations = n + 1
    bond_state.machines[machineId].release = release
    bond_state.attestedRelease[machineId][n] = release
    bond_state.anchorOf[machineId][n] = anchorId
    log Reattested(machineId=machineId, attestation=n, release=release)
    self._posture(machineId, n, posture)
