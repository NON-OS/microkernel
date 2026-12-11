# NOX work payment ABI, version 1

Status: DRAFT, proposed for freeze. Nothing here is deployed. The contracts
are TO BUILD under `nox/package/contracts/`; this page is the interface they and
the OS must agree on byte for byte.

This page fixes the on-chain surface through which NØNOS machines pay each
other for what they built and learned, and put collateral behind what they
sign. It covers:
- the three contracts and their slots in `nonos_nox_config`;
- every identifier derivation and tag;
- the EIP-712 domains and the one new typed struct;
- the TPM quote a machine registers with;
- every external function and event;
- the token rules the contracts keep.

What is frozen is the meaning and encoding of each item below. Once the
contracts compile, a selector table generated from them joins this page, and
a test pins every selector, event topic and typehash against it. After the
freeze, any change to them is a version bump.

## 1. Contracts and config slots

| Contract | Holds funds | `nonos_nox_config` slot | EIP-712 domain |
|---|---|---|---|
| NoxMachineBond | bonds, slash credit | `publisher_bond` | "NONOS Bond", "1" |
| NoxWorkSettlement | escrow, channels, bounties, fee pools | `settlement` | "NONOS Settlement", "1" |
| NoxJury | nothing | none (read through settlement) | none |

`listing_registry` names the address of NoxWorkSettlement: listings live there.
`escrow` (chunked fair delivery, `nonos_nox_chunks`) and `proof_anchor` are
not part of version 1 and stay `None`.

the kind table of settle_proto (`userland/settle_proto/src/kinds.rs`) addresses
the `publisher_bond` slot with two sets of calls. Kinds 27 and 28 are
NoxMachineBond. Kinds 2 to 5 (`bond(bytes32,uint256)`,
`setDeliveryAgent(bytes32,address)`, `requestUnbond(bytes32)`,
`withdraw(bytes32)`) are those of an earlier publisher bond, and NoxMachineBond
has none of them: on a version 1 deployment each reverts, moving nothing.
Every other selector the table sends to the five contracts exists on its
contract (47 of 51, checked against `forge inspect ... methodIdentifiers`).
The view table (`views.rs`) has the views of the same earlier bond in that slot
(`bondOf`, `deliveryAgentOf`, `MIN_BOND`, `UNBOND_DELAY`, `escrow`); they
revert on version 1, and its other 15 settlement and bond views exist.
`nox/package/contracts/tools/kinds_parity.py`, run by `tools/check.sh`,
holds both tables to the contracts.

All three are immutable: no proxy, no upgrade path, no owner that can move
funds. Bond and Settlement learn the address of each other at construction
(CREATE address prediction), and each refuses to deploy if the other does not
name it back.

Reusing the "NONOS Settlement" domain and its `Voucher` struct means
`nonos_nox_meter`, `capsule_payment` and `settle_proto` keep their typehash,
selectors and channel id unchanged.

## 2. Token rules the contracts keep

NOX is the V3_1 token at `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`
(`abi/nox_deployment.json`). Its behaviour, read from mainnet and exercised
on a fork in `nox/package/contracts/test/fork/`:
- a transfer fee the Safe can set, skipped when either side is fee exempt;
- a blacklist the Safe controls (`isBlacklisted`, `blacklistRenounced` false);
- a revert on a zero-amount transfer between two non-exempt addresses;
- pause and emergency-stop switches held by the Safe.

Observed on a local anvil fork of mainnet at block 26,550,7xx (2026-12-03),
with `fees()` = (0, 300, 0, 1000, 9000, 0, 0):
- a transfer into the Uniswap pair arrived at 97 of 100 sent;
- a wallet-to-wallet transfer and a buy from the pair arrived whole;
- a zero-amount wallet-to-wallet transfer reverted with `Error("8")`;
- P256VERIFY at `0x100` answered 1 for a valid vector.

The fee schedule is the Safe to change, so the contracts never rely on
the current zero wallet-to-wallet fee.

So:
1. Both contracts must be fee exempt before they accept funds. Every pull
   measures the balance change and reverts `FeeCharged` unless it equals the
   amount asked for.
2. No contract ever transfers zero.
3. Every payout is pull-based: value is credited, and its holder calls
   `withdrawCredit(to)` naming any destination. A blacklisted or reverting
   recipient blocks only itself.
4. A pause or blacklist of a contract by the Safe of the token freezes NOX in
   it. The contracts cannot prevent that; THREAT-MODEL records it.

## 3. Identifiers

Tags are `keccak256` of the ASCII label. The six already in
`nonos_nox_config::tags` keep their values.

| Tag | Label | Value |
|---|---|---|
| CHANNEL_TAG | NONOS.nox.channel.v1 | 0xf95e9f681f7516c5560dd2a92b8923ef2f81c398b248fe4a198e639a4c29c5dd |
| ORDER_TAG | NONOS.nox.order.v1 | 0x594b8b439878213a0e9d38906a542156dc8ba5805d7372e6ebe29d4fc2f057da |
| LISTING_TAG | NONOS.nox.listing.v1 | 0xfc28c341928084c4d621b5d5ca20ad5fe5f9626b525ba55ca86203e2b12545b4 |
| MACHINE_TAG | NONOS.nox.machine.v1 | 0x4b0a8e28678f37468eeb6687c2b93321e34a74f2d2789605f6df2d99223be52b |
| ENROL_TAG | NONOS.nox.enrol.v1 | 0x0b9e3c14506040646d7cf8f48669e70031be8ddcec9bead906afca9b14559884 |
| QUOTE_TAG | NONOS.nox.quote.v1 | 0xac44bbffc7dc33d58ff88cdbe74f0d695aca0114cb9100c9c7fb74a789d93d3d |
| IMAGE_TAG | NONOS.nox.image.v1 | 0x633228099b7191b82bcf3ed5de7a0609f5d002adc3fcc10e9afb7fc069691331 |
| BOUNTY_TAG | NONOS.nox.bounty.v1 | 0x3b936c1c4de2bda4dcaa3d14dfcd2a8dbce6edc880cccc9273b3d1334eac8ba2 |
| VAULT_TAG | NONOS.nox.vault.v1 | 0x73d3a317a97622bc1487af80d9eec9f89c80c314e4a80b88c938767317050bd6 |
| JURY_TAG | NONOS.nox.jury.v1 | 0x00be27992531df99da948e024070dff3d3b8760f85f0dc7f1907117a15720ed4 |

Derivations, all `keccak256(abi.encode(...))`:

    machineId  = (MACHINE_TAG, ekHash)
    enrolLeaf  = keccak256(keccak256(abi.encode(ENROL_TAG, ekHash, akX, akY)))
    imageId    = (IMAGE_TAG, pcrSelectHash, pcrDigest)
    quoteNonce = sha256(abi.encode(QUOTE_TAG, chainId, bond, machineId,
                        operator, refBlock, blockhash(refBlock)))
    listingId  = (LISTING_TAG, chainId, settlement, machineId, contentHash, salt)
    orderId    = (ORDER_TAG, chainId, settlement, buyer, listingId, orderNonce)
    channelId  = (CHANNEL_TAG, chainId, settlement, payer, payee, listingId,
                  openNonce)                          [unchanged from the meter]
    bountyId   = (BOUNTY_TAG, chainId, settlement, poster, postNonce)
    vaultCommit= (VAULT_TAG, bountyId, vaultHash, vaultKey)
    juryId     = (JURY_TAG, chainId, jury, subjectKind, subjectId, round)
    voteCommit = (juryId, machineId, vote, salt)

`ekHash` is BLAKE3 of the EK public area of the TPM, the key the device registry
already uses (`docs/proposals/nox-marketplace-seller-enrollment.md`).
`quoteNonce` is SHA-256 because it travels inside the TPM `extraData`.
`refBlock` must be one of the 256 most recent blocks when the quote lands.

## 4. Typed data

Existing, unchanged, "NONOS Settlement" domain:

    Voucher(bytes32 channelId,address payer,address payee,bytes32 listingId,
            bytes32 unit,uint256 cumulative,uint64 seq,uint64 expiry,
            bytes32 usageRoot)
    typehash 0x6481006cfbd6bb98804dafc05500eb2c23dbdb5206a1d046cdb9b2621c2780fe

New, "NONOS Bond" domain. Everything a bonded machine asserts is a Statement
signed by its operator key (secp256k1, keyring op 30, low-s):

    Statement(bytes32 machineId,uint8 kind,bytes32 subject,uint64 seq,
              bytes32 body,bytes32 release,uint32 attestation)
    typehash 0xbf243e78bed2fab9e21076f3679039139c8f60480e9ef6b286d9ccb06e7154e0

| kind | name | subject | body |
|---|---|---|---|
| 1 | LISTING | listingId | keccak256(abi.encode(Listing)) |
| 2 | RECEIPT | orderId or job id | BLAKE3 of the delivered result |
| 3 | SCORE | listingId | hash of the score claim on the published benchmark |
| 4 | CLAIM | bountyId | hash of the submitted solution |
| 5 | VOTE | juryId | voteCommit |

`release` is the imageId the machine says it ran; `attestation` is the index
of the machine attestation it ran under (0 is the registration quote).

Provable lying, each judged on chain with no human:
- **Equivocation**: two Statements with equal (machineId, kind, subject, seq)
  and different body, both validly signed.
- **Contradiction**: a Statement whose `release` differs from the imageId the
  machine attestation number `attestation` proved, or that names an
  attestation the machine never made.
- **Lost jury**: a jury majority found a RECEIPT or SCORE did not reproduce.

Each slashes the whole bond of the machine: half is credited to the prover, half
is spread over every other active bond by stake; the ekHash of the machine may
never register again.

## 5. The TPM quote

`quoteInfo` is the TPM 2.0 `TPMS_ATTEST` the AK signed, verbatim. The bond
contract parses it and requires:
- magic `0xff544347` (TPM_GENERATED_VALUE) and type `0x8018` (ATTEST_QUOTE);
- `extraData` exactly the 32-byte `quoteNonce` above;
- `sha256` over the `TPML_PCR_SELECTION` bytes equal to the release
  `pcrSelectHash`, and `pcrDigest` equal to its `pcrDigest`;
- an ECDSA P-256 signature (r, s) over `sha256(quoteInfo)` by (akX, akY),
  checked through the P256VERIFY precompile at address `0x100` (EIP-7951).

The AK reaches the TPM through the enrolment root: `enrolLeaf` must sit under
a root the timelock accepted. Root anchoring and its trust are in
`nox/package/contracts/spec/TPM-QUOTE.md`.

## 6 to 9. The contracts' calls

Sections 6 to 9 are on [NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md), numbered
as here: NoxMachineBond (6), NoxWorkSettlement (7), fees and pools (8) and
NoxJury (9). They are part of this version and frozen with it.
