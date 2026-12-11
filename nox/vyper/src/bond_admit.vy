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
        reproduced. The bond must reach the minimum and stay under the cap.
"""

uses: (bond_state, nox_flow)
import bond_state
import nox_flow


interface Enrolment:
    def admitted(leaf: bytes32) -> bool: view

MACHINE_TAG: constant(bytes32) = keccak256("NONOS.nox.machine.v1")
ENROL_TAG: constant(bytes32) = keccak256("NONOS.nox.enrol.v1")
QUOTE_TAG: constant(bytes32) = keccak256("NONOS.nox.quote.v1")
MAX_PROOF: constant(uint256) = 32

# Emitted with every attestation, recording the posture its quote bound.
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
    image: bytes32
    anchorId: bytes32
    refBlock: uint64

# Emitted when a machine registers and posts its first bond.
event Registered:
    machineId: indexed(bytes32)
    operator: indexed(address)
    owner: indexed(address)
    release: bytes32
    bond: uint256

# Emitted when an active machine records a new attestation.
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
    e: address = bond_state.enrolment
    if len(proof) == 0 and e != empty(address) and staticcall Enrolment(e).admitted(h):
        return True
    for p: bytes32 in proof:
        if convert(h, uint256) < convert(p, uint256):
            h = keccak256(concat(h, p))
        else:
            h = keccak256(concat(p, h))
    return h != empty(bytes32) and h in bond_state.enrolRoots


@internal
@view
def _quote(mid: bytes32, ak_x: bytes32, ak_y: bytes32, operator: address, image: bytes32,
           anchor: bytes32, ref_block: uint64, p: bond_state.Posture, q: Bytes[256], r: bytes32,
           s: bytes32) -> bytes32:
    """The release the quote proves, the measured image with the capsule set
    the quote binds, must count; NoxQuoteCheck judges the posture and checks
    the quote against the challenge folded with it. Returns that release."""
    rid: bytes32 = bond_state._release_id(image, p.releaseSet)
    assert bond_state._accepted(anchor, rid), "release not live"
    assert staticcall bond_state.quoteCheck.check(ak_x, ak_y, image,
                                                  self._challenge(mid, operator, ref_block), p, q, r, s)
    return rid


@internal
def _posture(mid: bytes32, n: uint32, p: bond_state.Posture):
    """Recorded for buyers and juries. The DMA confinement is judged before
    this; the capsule registry root is a digest of what was running at the
    quote, pids included, so it differs between machines on one release and
    is checked against the attestation document of the machine, not here."""
    log PostureAttested(machineId=mid, attestation=n, registryRoot=p.registryRoot,
                        dmaVendor=p.dmaVendor, dmaEnforcing=p.dmaEnforcing,
                        unconfinedGrants=p.unconfinedGrants, identityDevices=p.identityDevices)


@external
@nonreentrant
def register(r: Registration, posture: bond_state.Posture, quote: Bytes[256], sigR: bytes32, sigS: bytes32,
             enrolProof: DynArray[bytes32, MAX_PROOF], amount: uint256) -> bytes32:
    """
    @notice Registers a machine on a checked TPM quote, gives it the next
            draw slot, and pulls `amount` of NOX from the caller as its bond.
            Only the operator the quote binds may send it, so no one who
            sees a pending registration can send it again under another
            owner. The bond weighs in the draw only after WARMUP.
    @param r The endorsement key hash, attestation key, operator, owner,
             measured image, registry anchor and reference block.
    @param posture The DMA posture and release set the quote binds.
    @param quote The TPMS_ATTEST quote.
    @param sigR The r of the P-256 signature of the attestation key over the quote.
    @param sigS The s of that signature.
    @param enrolProof The Merkle proof of the enrolment of the attestation key.
    @param amount The bond pulled from the caller.
    @return The machine id, derived from the endorsement key hash.
    @dev Reverts if the operator or owner is zero, if the caller is not the
         operator, if the machine is already
         registered, if the attestation key is not enrolled, if `amount` is
         below the minimum bond or over the cap, if the contract is
         insolvent, if the release does not count, if the reference block is
         not one of the last 256, or if NoxQuoteCheck refuses the quote.
    """
    assert r.operator != empty(address) and r.owner != empty(address), "zero address"
    self._r_not_operator(msg.sender == r.operator)
    mid: bytes32 = keccak256(abi_encode(MACHINE_TAG, r.ekHash))
    assert bond_state.machines[mid].status == bond_state.UNREGISTERED, "already registered"
    assert self._enrolled(r, enrolProof), "not enrolled"
    assert amount >= bond_state.minBond, "bond too small"
    bond_state._within_cap(amount)
    assert bond_state._solvent(nox_flow.nox.address), "insolvent"
    rid: bytes32 = self._quote(mid, r.akX, r.akY, r.operator, r.image, r.anchorId, r.refBlock,
                               posture, quote, sigR, sigS)
    bond_state.slots += 1
    slot: uint32 = bond_state.slots
    bond_state._touch(mid)
    bond_state.machines[mid] = bond_state.Machine(
        operator=r.operator, slot=slot, attestations=1, status=bond_state.ACTIVE, exitAt=0,
        owner=r.owner, akX=r.akX, akY=r.akY, release=rid, bond=amount, locked=0, rewardDebt=0)
    bond_state.machineAtSlot[slot] = mid
    bond_state.attestedRelease[mid][0] = rid
    bond_state.anchorOf[mid][0] = r.anchorId
    bond_state.totalBonded += amount
    bond_state._weigh_in(mid, amount)
    bond_state._rebase(mid)
    nox_flow.pull(msg.sender, amount)
    log Registered(machineId=mid, operator=r.operator, owner=r.owner, release=rid, bond=amount)
    self._posture(mid, 0, posture)
    return mid


@external
def reattest(machineId: bytes32, image: bytes32, anchorId: bytes32, refBlock: uint64,
             posture: bond_state.Posture, quote: Bytes[256], sigR: bytes32, sigS: bytes32):
    """
    @notice Records a new attestation for an active machine on a fresh TPM
            quote and makes its release the current one of the machine.
    @param machineId The machine attesting.
    @param image The measured image id the quote proves.
    @param anchorId The registry anchor the release is reproduced under, or
                    zero for a genesis release.
    @param refBlock The recent block the challenge of the quote is bound to.
    @param posture The DMA posture and release set the quote binds.
    @param quote The TPMS_ATTEST quote.
    @param sigR The r of the P-256 signature of the attestation key over the quote.
    @param sigS The s of that signature.
    @dev Reverts if the machine is unknown, if the caller is not its
         operator, if it is not active, if the release does not count, if the
         reference block is not one of the last 256, or if NoxQuoteCheck
         refuses the quote.
    """
    m: bond_state.Machine = bond_state._machine(machineId)
    self._r_not_operator(msg.sender == m.operator)
    assert m.status == bond_state.ACTIVE, "not active"
    release: bytes32 = self._quote(machineId, m.akX, m.akY, m.operator, image, anchorId, refBlock,
                                   posture, quote, sigR, sigS)
    n: uint32 = m.attestations
    bond_state.machines[machineId].attestations = n + 1
    bond_state.machines[machineId].release = release
    bond_state.attestedRelease[machineId][n] = release
    bond_state.anchorOf[machineId][n] = anchorId
    bond_state._sync(machineId)
    log Reattested(machineId=machineId, attestation=n, release=release)
    self._posture(machineId, n, posture)


@internal
@pure
def _r_not_operator(ok: bool):
    """
    @dev Reverts with "not operator" unless ok.
    """
    assert ok, "not operator"
