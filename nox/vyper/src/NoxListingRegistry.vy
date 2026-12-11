# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxListingRegistry
@notice The releases a publisher offers, each with the hash of its signed
        release document and the URI it is fetched from, recorded so any
        machine finds new and withdrawn releases from the chain
        (docs/nox/os-features.md, piece 7). A row is one release of one
        listing, keyed by (listingId, releaseId); the listing id is
        recomputed here from the publisher key and the app id hash as
        marketplace_abi derives it. The first publish of a row binds it to
        the machine (bond) it names; only the operator of that machine,
        while the machine is active in NoxMachineBond, updates the row by
        publishing it again or withdraws it. A withdrawal is final. The
        contract cannot check the publisher Ed25519 or ML-DSA-65
        signature: readers check the release document against its hash
        offline and accept a row only when its machine is the machine of
        the work listing that the publisher-signed commerce block names
        (NoxWorkSettlement.listingOf). No NOX moves. No owner,
        admin, pause, setter or upgrade path: the bond is fixed at
        deployment.
"""

interface MachineBond:
    def isActive(machineId: bytes32) -> bool: view
    def operatorOf(machineId: bytes32) -> address: view

# keccak256("NONOS.nox.listing.v1"), nonos_nox_config tags.rs LISTING_TAG.
LISTING_TAG: constant(bytes32) = keccak256("NONOS.nox.listing.v1")
# The OS MAX_URL (settle_proto fetch/form.rs): registry_log.rs drops a
# Published log whose URI is empty or longer.
MAX_URI: public(constant(uint256)) = 256
NAME: constant(String[13]) = "NONOS Listing"
VERSION: constant(String[1]) = "1"


# the four words of releaseOf, as the landed check of the wallet reads them.
struct Release:
    releaseHash: bytes32
    bondId: bytes32
    publishedAt: uint64
    withdrawn: bool


# Emitted on every publish of a release, its first and each update. The OS
# reads listingId, releaseId and bondId as topics 1 to 3 and releaseHash and
# uri as data (settle_proto registry_log.rs).
event Published:
    listingId: indexed(bytes32)
    releaseId: indexed(bytes32)
    releaseHash: bytes32
    bondId: indexed(bytes32)
    uri: String[MAX_URI]

# Emitted when a release is withdrawn; no data.
event Withdrawn:
    listingId: indexed(bytes32)
    releaseId: indexed(bytes32)


bond: public(immutable(MachineBond))
releases: HashMap[bytes32, HashMap[bytes32, Release]]


@deploy
def __init__(bond_: MachineBond):
    """
    @notice Fixes the machine bond whose active machines publish.
    @param bond_ The NoxMachineBond.
    @dev Reverts if `bond_` is the zero address.
    """
    assert bond_.address != empty(address), "zero bond"
    bond = bond_


@internal
@view
def _operating(bondId: bytes32):
    """The caller is the operator of an active machine `bondId`."""
    assert staticcall bond.operatorOf(bondId) == msg.sender, "not operator"
    assert staticcall bond.isActive(bondId), "machine not active"


@external
@pure
def listingIdOf(publisherKey: bytes32, appIdHash: bytes32) -> bytes32:
    """
    @notice Returns the listing id the registry records a publish under.
    @param publisherKey the Ed25519 key of the publisher.
    @param appIdHash keccak256 of the app id.
    @return keccak256(abi_encode(LISTING_TAG, publisherKey, appIdHash)).
    """
    return keccak256(abi_encode(LISTING_TAG, publisherKey, appIdHash))


@external
@nonreentrant
def publish(publisherKey: bytes32, appIdHash: bytes32, releaseId: bytes32,
            releaseHash: bytes32, bondId: bytes32, uri: String[MAX_URI]) -> bytes32:
    """
    @notice Publishes a release, or updates the hash and URI of a release
            its machine published before.
    @param publisherKey the Ed25519 key of the publisher.
    @param appIdHash keccak256 of the app id.
    @param releaseId The release id (marketplace_abi release_id).
    @param releaseHash keccak256 of the v3 signing bytes of the release.
    @param bondId The machine id in NoxMachineBond the row is bound to.
    @param uri Where the signed release document is fetched from.
    @return The listing id.
    @dev Reverts if `releaseHash` is zero, `uri` is empty or longer than
         MAX_URI, the caller is not the operator of machine `bondId`, the
         machine is not active, the row was withdrawn, or the row is bound
         to another machine.
    """
    assert releaseHash != empty(bytes32), "zero release hash"
    assert len(uri) != 0, "empty uri"
    self._operating(bondId)
    lid: bytes32 = keccak256(abi_encode(LISTING_TAG, publisherKey, appIdHash))
    row: Release = self.releases[lid][releaseId]
    if row.publishedAt != 0:
        assert not row.withdrawn, "withdrawn"
        assert row.bondId == bondId, "other bond"
    self.releases[lid][releaseId] = Release(releaseHash=releaseHash, bondId=bondId,
                                            publishedAt=convert(block.number, uint64),
                                            withdrawn=False)
    log Published(listingId=lid, releaseId=releaseId, releaseHash=releaseHash, bondId=bondId,
                  uri=uri)
    return lid


@external
@nonreentrant
def withdraw(listingId: bytes32, releaseId: bytes32):
    """
    @notice Withdraws a release for good.
    @param listingId The listing id.
    @param releaseId The release id.
    @dev Reverts if the release was never published or is already
         withdrawn, the caller is not the operator of the machine the row is
         bound to, or that machine is not active.
    """
    row: Release = self.releases[listingId][releaseId]
    assert row.publishedAt != 0, "unknown release"
    assert not row.withdrawn, "withdrawn"
    self._operating(row.bondId)
    self.releases[listingId][releaseId].withdrawn = True
    log Withdrawn(listingId=listingId, releaseId=releaseId)


@external
@view
def releaseOf(listingId: bytes32, releaseId: bytes32) -> Release:
    """
    @notice Returns a release row.
    @param listingId The listing id.
    @param releaseId The release id.
    @return The release hash, the machine the row is bound to, the block of
            its latest publish, and whether it is withdrawn; all zero for a
            release never published.
    """
    return self.releases[listingId][releaseId]


@external
@view
def eip712Domain() -> (bytes1, String[13], String[1], uint256, address, bytes32,
                       DynArray[uint256, 1]):
    """
    @notice Returns the EIP-712 domain the OS checks this registry by
            (EIP-5267): "NONOS Listing", version 1, this chain and this
            contract, no salt and no extensions. The registry verifies no
            signature.
    @return The fields bitmap 0x0f, name, version, chain id, verifying
            contract, salt and extensions.
    """
    return (0x0f, NAME, VERSION, chain.id, self, empty(bytes32), [])
