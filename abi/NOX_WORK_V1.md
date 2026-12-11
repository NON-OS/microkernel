# NOX work contracts ABI

This page is the interface between the OS and the NOX work contracts in
`nox/vyper/src` (Vyper 0.4.3, not deployed): the contracts and their config
slots, the token behaviour they rely on, the identifiers, the typed data and
the TPM quote. The calls, events and structs of each contract are on
[NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md). The Vyper sources are the
source of truth. Where the tables of the OS (`userland/settle_proto/src/kinds.rs`,
`views.rs`, `market/topics.rs`) disagree with them, the differences are
listed once, in `docs/nox/os-contracts.md`, "OS and Vyper ABI differences",
and `nox/vyper/tests/test_os_abi.py` fails on any other.

## 1. Contracts and config slots

| Contract | Holds NOX | `nonos_nox_config` slot | EIP-712 domain |
|---|---|---|---|
| NoxMachineBond | bonds, credits, undistributed slash shares | `PublisherBond` | "NONOS Bond", "1" |
| NoxWorkSettlement | held payments, channel deposits, bounties, pools, credits | `Settlement` | "NONOS Settlement", "1" |
| NoxJury | appeal deposits, credits | `Jury` | none |
| NoxReleaseRegistry | challenge fees and stakes, credits | `ReleaseRegistry` | none |
| NoxQuoteCheck | nothing | none | none |

Listings live in the settlement; the `ListingRegistry` slot and its "NONOS
Listing" domain belong to a different contract and stay `None`, as do
`Escrow` and `ProofAnchor`. The `ProofBounty` slot names
`nox/package/contracts/src/NoxProofBounty.sol`, which has no counterpart in
the Vyper set.

The contracts are paired at construction and refuse to deploy otherwise:

- NoxMachineBond takes the token, settlement, jury, release
  registry, the quote check (its runtime code hash is a constant), up to three
  further client contracts, one to four enrolment roots, up to four genesis
  releases, the minimum bond, and the held-bond cap start and ceiling. The
  registry is its first client.
- NoxWorkSettlement takes the token, bond, jury, team address, the held-funds
  cap start and ceiling and the jury fee, and requires
  `bond.settlement()` to be itself and `bond.jury()` to be the jury.
- NoxJury takes the bond, the settlement and up to four clients, and requires
  `bond.jury()` to be itself, `bond.settlement()` to be the settlement, and
  each client to be a bond client.
- NoxReleaseRegistry takes the bond, jury, jury fee and challenge stake, and
  requires `bond.isClient(self)`. No contract takes a treasury: what one
  would receive is burned with `burn` on $NOX.

## 2. Token behaviour the contracts rely on

$NOX runs its final implementation (`abi/NOX_CONTRACTS.md`). Transfers
between a wallet and a contract are untaxed; only the listed pair is taxed.
The contracts do not depend on that. `nox/vyper/src/nox_flow.vy`:

1. measures every pull by the balance change and reverts `"fee charged"`
   unless it equals the amount;
2. never moves zero;
3. pays every payout as a credit, withdrawn by its holder to any address it
   names, so a recipient that reverts blocks only itself.

NoxMachineBond also refuses new bond while its NOX balance is below what it
owes (`solvent()`).

## 3. Identifiers

Tags are `keccak256` of the ASCII label. `nonos_nox_config::tags` holds the
same values.

| Tag | Label | Value |
|---|---|---|
| CHANNEL_TAG | NONOS.nox.channel.v1 | 0xf95e9f681f7516c5560dd2a92b8923ef2f81c398b248fe4a198e639a4c29c5dd |
| ORDER_TAG | NONOS.nox.order.v1 | 0x594b8b439878213a0e9d38906a542156dc8ba5805d7372e6ebe29d4fc2f057da |
| LISTING_TAG | NONOS.nox.listing.v1 | 0xfc28c341928084c4d621b5d5ca20ad5fe5f9626b525ba55ca86203e2b12545b4 |
| MACHINE_TAG | NONOS.nox.machine.v1 | 0x4b0a8e28678f37468eeb6687c2b93321e34a74f2d2789605f6df2d99223be52b |
| ENROL_TAG | NONOS.nox.enrol.v1 | 0x0b9e3c14506040646d7cf8f48669e70031be8ddcec9bead906afca9b14559884 |
| QUOTE_TAG | NONOS.nox.quote.v1 | 0xac44bbffc7dc33d58ff88cdbe74f0d695aca0114cb9100c9c7fb74a789d93d3d |
| IMAGE_TAG | NONOS.nox.image.v1 | 0x633228099b7191b82bcf3ed5de7a0609f5d002adc3fcc10e9afb7fc069691331 |
| RELEASE_TAG | NONOS.nox.release.v1 | 0x77721460c4979894ffb77be556e591c2530f4f8cf95f1677009b6b0659ff9519 |
| BOUNTY_TAG | NONOS.nox.bounty.v1 | 0x3b936c1c4de2bda4dcaa3d14dfcd2a8dbce6edc880cccc9273b3d1334eac8ba2 |
| VAULT_TAG | NONOS.nox.vault.v1 | 0x73d3a317a97622bc1487af80d9eec9f89c80c314e4a80b88c938767317050bd6 |
| JURY_TAG | NONOS.nox.jury.v1 | 0x00be27992531df99da948e024070dff3d3b8760f85f0dc7f1907117a15720ed4 |
| ANCHOR_TAG | NONOS.nox.anchor.v1 | 0x9776ed79da77f4caddfefd1f6c13acaa214c5be262cd17b8410a915003446fda |

Derivations, `keccak256(abi.encode(...))` unless stated:

    machineId  = (MACHINE_TAG, ekHash)
    enrolLeaf  = keccak256(keccak256(abi.encode(ENROL_TAG, ekHash, akX, akY)))
    imageId    = (IMAGE_TAG, sha256(pcrSelection), pcrDigest)
    releaseId  = (RELEASE_TAG, imageId, releaseSet)
    challenge  = sha256(abi.encode(QUOTE_TAG, chainId, bond, machineId,
                        operator, refBlock, blockhash(refBlock)))
    listingId  = (LISTING_TAG, chainId, settlement, machineId, contentHash, salt)
    orderId    = (ORDER_TAG, chainId, settlement, buyer, listingId, orderNonce)
    channelId  = (CHANNEL_TAG, chainId, settlement, payer, payee, listingId,
                  openNonce)
    bountyId   = (BOUNTY_TAG, chainId, settlement, poster, postNonce)
    vaultCommit= (VAULT_TAG, bountyId, vaultHash, vaultKey)
    juryId     = (JURY_TAG, chainId, jury, subjectKind, subjectId, round)
    voteCommit = (juryId, machineId, vote, salt)
    anchorId   = (ANCHOR_TAG, chainId, registry, publisher, sourceHash,
                  recipeDigest)
    claimId    = (anchorId, digest)

`ekHash` is BLAKE3 of the EK public area of the TPM. `refBlock` must be one of
the 256 blocks before the call. `round` is 0 for a first panel and 2 for an
appeal panel. `orderNonce` and `postNonce` count per caller from 0;
`openNonce(payer)` is readable.

## 4. Typed data

"NONOS Settlement" domain, signed by the payer of a channel:

    Voucher(bytes32 channelId,address payer,address payee,bytes32 listingId,
            bytes32 unit,uint256 cumulative,uint64 seq,uint64 expiry,
            bytes32 usageRoot)
    typehash 0x6481006cfbd6bb98804dafc05500eb2c23dbdb5206a1d046cdb9b2621c2780fe

"NONOS Bond" domain, signed by the operator of a bonded machine key (secp256k1,
keyring op 30, low s, v 27 or 28):

    Statement(bytes32 machineId,uint8 kind,bytes32 subject,uint64 seq,
              bytes32 body,bytes32 release,uint32 attestation)
    typehash 0xbf243e78bed2fab9e21076f3679039139c8f60480e9ef6b286d9ccb06e7154e0

Both domains are `EIP712Domain(string name,string version,uint256 chainId,
address verifyingContract)`, computed per call. Each contract returns its
own from `eip712Domain()` (EIP-5267): fields `0x0f`, the name, "1", the
chain id, the contract, a zero salt and no extensions.

| kind | name | subject | body | checked on chain by |
|---|---|---|---|---|
| 1 | LISTING | listingId | keccak256(abi.encode(Listing)) | `list` |
| 2 | RECEIPT | orderId or job id | BLAKE3 of the delivered result | none |
| 3 | SCORE | listingId | the hash of the score claim (`skill_pack.md`) | none |
| 4 | CLAIM | bountyId | the hash of the solution | `claimBounty` |
| 5 | VOTE | juryId | voteCommit | none; `commitVote` takes the commit directly |

`list` and `claimBounty` also require the machine to be active, `release`
to equal the machine current release and `attestation + 1` to equal its
attestation count. `release` is a releaseId.

Any validly signed Statement, of any kind, is evidence for a slash:

- Equivocation (`proveEquivocation`, reason 1): two Statements with equal
  machineId, kind, subject and seq and different body.
- Contradiction (`proveContradiction`, reason 2): a Statement whose
  `attestation` the machine never made, or whose `release` differs from the
  release that attestation recorded.

The slash of a client (`slashFor`, reason 3) follows a verdict it received. Each
takes the whole bond of the machine: half is credited to the prover, the rest is
spread over the other active bonds, or burned when none is active
(`Burned`). A slashed machine id cannot register again.

## 5. The TPM quote

`register` and `reattest` take a `Posture` and a TPM 2.0 `TPMS_ATTEST` quote
of at most 256 bytes, signed by the attestation key. NoxQuoteCheck requires:

- `dmaVendor` 1 to 4 (VT-d, AMD-Vi, SMMUv3, DART), `dmaEnforcing` true,
  `unconfinedGrants` 0 and `identityDevices` 0;
- magic `0xff544347` and type `0x8018`;
- `extraData` equal to BLAKE3 of `"nonos.attest.bind.v4" | challenge |
  registryRoot | releaseSet | dmaVendor (1 byte) | dmaEnforcing (1 byte) |
  unconfinedGrants (4 bytes, big-endian) | identityDevices (4 bytes,
  big-endian)`, as `src/security/attest_doc/binding.rs` folds it;
- `keccak256(abi.encode(IMAGE_TAG, sha256(pcrSelection), pcrDigest))` equal
  to the `image` given;
- a P-256 signature (r, s) over `sha256(quote)` by (akX, akY), checked
  through the P256VERIFY precompile at `0x100` (EIP-7951).

The bond then requires `enrolLeaf` to reach one of its enrolment roots
(sorted-pair keccak256 Merkle proof, at most 32 nodes), and the releaseId to
count: either the registry reports `reproduced(anchorId, releaseId)`, or
`anchorId` is zero, the releaseId is a genesis release, and fewer than 180
days have passed since the bond was deployed. Every attestation emits
`PostureAttested`.
