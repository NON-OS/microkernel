# Releases and anchors

This page specifies `NoxReleaseRegistry`, `NoxListingRegistry` and `NoxProofAnchor`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxReleaseRegistry

Purpose: release digests anchored on chain and attested by bonded machines
that rebuilt them. The bond asks it whether a release counts.

State: anchors (publisher, source hash, recipe digest, claimed digest,
time), claims keyed by `keccak256(abi_encode(anchorId, digest))` (state,
attesters, challenger, fee, stake, jury), attestations per anchor and
machine, the latest window end per claim, `held`, `credit`,
`totalCredit`. Immutables: bond, jury, `juryFee`, `stake`.
Claim states: unclaimed, open, challenged, refuted, upheld.

| Function | Caller | Effect |
|---|---|---|
| `publish(sourceHash, recipeDigest, digest) -> bytes32` | anyone | Anchors a source and recipe with the digest the caller claims. |
| `attest(anchorId, machineId, digest)` | machine operator | Records a rebuild to `digest`, once per machine and anchor, at most 9 attesters per claim, while the claim is open or upheld; locks one seat lock of bond for 7 days. |
| `releaseLock(anchorId, machineId)` | anyone | After the 7 days, unless the claim is challenged, unlocks the bond of the attester. |
| `challenge(anchorId, digest) -> bytes32` | anyone | For an open claim with attesters, pulls `juryFee + stake` and opens a jury excluding the attesters, on the subject `keccak256(abi_encode(claimId, n))` for its n-th challenge (at most 2^32), so a claim whose jury failed can be challenged again; one jury at a time per claim. |
| `onVerdict(juryId, outcome, failed, winners)` | jury | Applies the verdict, below. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |

`reproduced(anchorId, digest)` is true when the claim is upheld, or open
with at least 3 attesters and every attestation window passed, or
challenged after it met those two (a challenge alone never stops the
machines on a release). A verdict that the digest reproduces upholds the
claim; one that it does not refutes it, and every attester with bond left
is slashed for the challenger. A failed jury reopens the claim, returns
the stake and burns the jury fee. The table in `economics.md` gives where the
fee and stake go.

Views: `reproduced`, `claimOf`, `challenges` (challenges opened per
claim), and the getters of the state above.

Events: `Anchored`, `Attested`, `LockReleased`, `Challenged`, `Upheld`,
`Refuted`, `ChallengeFailed`, `AttesterSlashed`, `AttesterGone`,
`Credited`, `CreditWithdrawn`.

Reverts: `"not paired"`, `"zero address"`, `"zero digest"`, `"already
anchored"`, `"unknown anchor"`, `"not operator"`, `"already attested"`,
`"wrong claim state"`, `"too few machines"` (`challenge`; review J2),
`"too many attesters"`, `"not attested"`,
`"already released"`, `"still locked"`, `"no attesters"`, `"not jury"`,
`"unknown jury"`, `"nothing to withdraw"`, and `nox_flow` reasons.

| Constant | Value |
|---|---|
| attestation window | 7 days |
| quorum | 3 attesters |
| attesters per claim | 9 |
| jury subject kind | 4 (the settlement uses 1 to 3) |

## NoxListingRegistry

Purpose: the releases a publisher offers, each with the hash of its signed
release document and the URI it is fetched from, so a machine finds new and
withdrawn releases from the chain (`docs/nox/os-features.md`, piece 7). It
serves the ListingRegistry slot of the OS: kinds 6 and 7 of
`userland/settle_proto/src/kinds.rs`, views 40 and 41 of `views.rs`, and the
two logs `settle_proto/src/registry_log.rs` reads. No NOX moves.

A row is one release of one listing, keyed by `(listingId, releaseId)`.
The listing id is recomputed from the call as marketplace_abi derives it:
`keccak256(abi_encode(LISTING_TAG, publisherKey, appIdHash))`, with
`LISTING_TAG = keccak256("NONOS.nox.listing.v1")`. The release id is taken
as given. The bond id is a machine id of `NoxMachineBond`. The first
publish of a row binds it to that machine for good. On the work market
kind 6 of the wallet names the bonded machine typed on its publish screen
(`capsule_wallet_nonos/src/wallet/intent/machine.rs`);
`tests/test_fork_wallet_publish.py` sends that calldata, pinned in
`tests/fixtures/wallet_publish.json`, on a mainnet fork.

State: per row the release hash, the machine (`bondId`), the block of its
latest publish (`publishedAt`) and `withdrawn`. Immutable: `bond`.

| Function | Caller | Effect |
|---|---|---|
| `publish(publisherKey, appIdHash, releaseId, releaseHash, bondId, uri) -> bytes32` | operator of machine `bondId`, while it is active | Requires a nonzero `releaseHash` and a `uri` of 1 to `MAX_URI` bytes. A new row is bound to `bondId`; a row published before is updated, its hash, URI and block replaced, only by the same machine and only while not withdrawn. Emits `Published` on every publish. Returns the listing id. |
| `withdraw(listingId, releaseId)` | operator of the machine of the row, while it is active | Marks a published row withdrawn, for good, and emits `Withdrawn`. |

Views: `releaseOf(listingId, releaseId)` (release hash, machine, block of
the latest publish, withdrawn; four static words, all zero for a row never
published), `listingIdOf(publisherKey, appIdHash)`, `bond`, `MAX_URI`,
`eip712Domain` ("NONOS Listing", version 1, this chain and this contract;
the registry verifies no signature; the OS start-up check reads it,
`capsule_nox_settle/src/chain/check.rs`).

Events: `Published(listingId indexed, releaseId indexed, releaseHash,
bondId indexed, uri)` and `Withdrawn(listingId indexed, releaseId
indexed)`, whose topic0 values are those pinned in
`settle_proto/src/registry_topics.rs`.

Reverts: `"zero bond"` (constructor), `"zero release hash"`, `"empty
uri"`, `"not operator"`, `"machine not active"`, `"withdrawn"`, `"other
bond"`, `"unknown release"`. A `uri` longer than `MAX_URI` fails ABI
decoding with no reason. `publish` and `withdraw` are `@nonreentrant`;
the only calls they make are static calls to the bond.

| Constant | Value |
|---|---|
| `LISTING_TAG` | `0xfc28c341928084c4d621b5d5ca20ad5fe5f9626b525ba55ca86203e2b12545b4` |
| `MAX_URI` | 256 bytes, the OS `MAX_URL` (`settle_proto/src/fetch/form.rs`) |

## NoxProofAnchor

Purpose: records the block by which a 32-byte hash existed, under a kind
and a scope (`docs/nox/os-features.md`, piece 8). It serves the OS
ProofAnchor slot: kind 8 and view 50. Kind 1 is a release proof anchor:
one `proof_anchors` word of a schema 3 release, scoped to its listing id
(`capsule_wallet_nonos/src/wallet/intent/entry_release.rs`). No NOX moves.

State: per `(anchor, kind, scope)` the block of its first anchoring.
Immutables: none.

| Function | Caller | Effect |
|---|---|---|
| `anchor(anchor, kind, scope)` | anyone | Requires a nonzero `anchor` and `kind == RELEASE_PROOF`. Records the block and emits `Anchored` if the triple was never anchored; otherwise changes nothing and emits nothing. |

Views: `anchoredAt(anchor, kind, scope)` (the block of the first
anchoring, 0 if none), `RELEASE_PROOF`.

Events: `Anchored(anchor indexed, kind indexed, scope indexed, sender)`.

Reverts: `"zero anchor"`, `"unknown kind"`. A `kind` above 255 fails ABI
decoding with no reason.

| Constant | Value |
|---|---|
| `RELEASE_PROOF` | 1 |
