# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The TPM quote check the machine bond calls
@notice Stateless: for a challenge the bond computed, it judges the posture a
        NØNOS kernel binds into its quote (device DMA confined: a known IOMMU
        enforcing, no grant unconfined, no device in an identity domain), folds challenge and
        posture into the qualifyingData as src/security/attest_doc/binding.rs
        does (nonos.attest.bind.v4: the registry root, then the release set),
        and checks the quote against it, the image of the release id and the
        attestation the P-256 signature of the key. Reverts on any failure. No
        state, no owner; the bond takes only the contract with this code,
        by its code hash.
"""

import bond_tpm
import bond_blake3

# the domain separator of binding.rs, before the challenge, root and posture.
BIND_CONTEXT: constant(Bytes[20]) = b"nonos.attest.bind.v4"

struct Posture:
    registryRoot: bytes32
    releaseSet: bytes32
    dmaVendor: uint8
    dmaEnforcing: bool
    unconfinedGrants: uint32
    identityDevices: uint32


@internal
@pure
def _bound(challenge: bytes32, p: Posture) -> bytes32:
    e: uint8 = 0
    if p.dmaEnforcing:
        e = 1
    return bond_blake3._hash(concat(BIND_CONTEXT, challenge, p.registryRoot, p.releaseSet,
                                    convert(p.dmaVendor, bytes1), convert(e, bytes1),
                                    convert(p.unconfinedGrants, bytes4),
                                    convert(p.identityDevices, bytes4)))


@external
@view
def check(akX: bytes32, akY: bytes32, release: bytes32, challenge: bytes32, posture: Posture,
          quote: Bytes[256], sigR: bytes32, sigS: bytes32) -> bool:
    # Device DMA is confined, as the kernel defines it (binding.rs; held by
    # userland/kernel_proofs confine_posture): a known remapping unit (1
    # VT-d, 2 AMD-Vi, 3 SMMUv3, 4 DART) enforcing, no grant left unconfined,
    # and no device left able to reach all of memory (identity domain or
    # passthrough).
    assert posture.dmaVendor >= 1 and posture.dmaVendor <= 4, "dma not confined"
    assert posture.dmaEnforcing and posture.unconfinedGrants == 0, "dma not confined"
    assert posture.identityDevices == 0, "dma not confined"
    bond_tpm._check(akX, akY, release, self._bound(challenge, posture), quote, sigR, sigS)
    return True
