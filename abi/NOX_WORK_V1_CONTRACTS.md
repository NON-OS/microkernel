# NOX work contracts ABI: contracts, token and identifiers

This page covers the contracts and their config slots, the token behaviour
they rely on, and the identifiers they use.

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
  further client contracts, the TPM challenge, up to four genesis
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
| QUOTE_TAG | NONOS.nox.quote.v1 | 0xac44bbffc7dc33d58ff88cdbe74f0d695aca0114cb9100c9c7fb74a789d93d3d |
| IMAGE_TAG | NONOS.nox.image.v1 | 0x633228099b7191b82bcf3ed5de7a0609f5d002adc3fcc10e9afb7fc069691331 |
| RELEASE_TAG | NONOS.nox.release.v1 | 0x77721460c4979894ffb77be556e591c2530f4f8cf95f1677009b6b0659ff9519 |
| BOUNTY_TAG | NONOS.nox.bounty.v1 | 0x3b936c1c4de2bda4dcaa3d14dfcd2a8dbce6edc880cccc9273b3d1334eac8ba2 |
| VAULT_TAG | NONOS.nox.vault.v1 | 0x73d3a317a97622bc1487af80d9eec9f89c80c314e4a80b88c938767317050bd6 |
| JURY_TAG | NONOS.nox.jury.v1 | 0x00be27992531df99da948e024070dff3d3b8760f85f0dc7f1907117a15720ed4 |
| ANCHOR_TAG | NONOS.nox.anchor.v1 | 0x9776ed79da77f4caddfefd1f6c13acaa214c5be262cd17b8410a915003446fda |

Derivations, `keccak256(abi.encode(...))` unless stated:

    machineId  = (MACHINE_TAG, ekHash), or (MACHINE_TAG, ekHash, n) after
                 n not-genuine TPM verdicts (bond machineIdOf)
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
