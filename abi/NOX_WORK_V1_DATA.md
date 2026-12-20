# NOX work contracts ABI: typed data and the TPM quote

This page covers the typed data the contracts verify and the TPM quote a
machine presents.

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

No list admits the machine: anyone may later have a jury check that it runs
in a genuine TPM through NoxTpmChallenge. The bond requires the releaseId to
count: either the registry reports `reproduced(anchorId, releaseId)`, or
`anchorId` is zero, the releaseId is a genesis release, and fewer than 180
days have passed since the bond was deployed. Every attestation emits
`PostureAttested`.
