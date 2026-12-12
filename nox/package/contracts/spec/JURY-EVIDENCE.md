# What a vote bit means

NoxJury counts commit-reveal bits and never sees the evidence. This page
gives, for each subject kind, what the bits assert and the off-chain
formats a juror reads. The formats are implemented in
`userland/nonos_nox_work` (`vault.rs`, `nevl.rs`) and
`userland/nonos_nox_chunks` (`vault_wrap.rs`), not in these contracts; the
contracts fix only the hashes and commitments named below.

| Subject kind | Opened by | Bits |
|---|---|---|
| 1 settlement bounty | `openVault` | bit i: claim i passes the vault tests |
| 2 escrowed order | `contest` | bit 0: the delivery matches `contentHash` and passes its sealed tests |
| 3 score | `challengeScore` | bit 0: the score in `claimHash` reproduces |
| 4 release digest | `NoxReleaseRegistry.challenge` | bit 0: the release rebuilds to the digest ([RELEASE-REGISTRY.md](RELEASE-REGISTRY.md)) |
| 5 proof bounty | `NoxProofBounty.judge` | bit i: claim the proof checks of i; bit 7 on a sealed-tests bounty: the seal did not open ([PROOF-BOUNTY.md](PROOF-BOUNTY.md)) |

A juror that cannot judge commits nothing. Fewer than three reveals redraw
a first panel once and then fail, and a failed panel slashes no one
([SPEC.md](SPEC.md), NoxJury).

## Bounties (kind 1)

The hidden tests of the poster are one archive, encrypted with
ChaCha20-Poly1305 under a fresh 32-byte `vaultKey` and a zero nonce.
`vaultHash` is the SHA-256 of the ciphertext, and `post` records
`vaultCommit = keccak256(abi.encode(VAULT_TAG, bountyId, vaultHash,
vaultKey))`. `openVault` publishes the key once claims have closed.

A CLAIM Statement `body` is the SHA-256 of the solution of the claimant. A
juror checks the ciphertext against `vaultHash` and the commitment, decrypts
it, runs the tests against the solution of each claim in claim order, and sets
bit i when claim i passes. The earliest set bit wins.

## Sealed proof bounties (kind 5)

The vault is the one above, its key wrapped to each juror
([PROOF-BOUNTY.md](PROOF-BOUNTY.md), Sealed tests). The archive and the
solution of a claim are each a file set
(`userland/nonos_nox_work/src/files.rs`): the archive holds test files,
the solution the worktree they run on, and a claim passes when every test
file passes in the box of the juror
(`userland/agent_forge/src/forge/jury_run.rs`). A `proofHash` is the
SHA-256 of the solution. A juror sets bit 7 alone when its wrap does not
open, when the vault does not match `vaultCommit` or holds no test file a
runner takes, or when the seal or the vault is still missing as its commit
window closes; clears bit i for a claim not revealed, not served or not
hashing to its `proofHash`; and commits nothing with no seal key of its own
or a test run it cannot finish
(`userland/nonos_nox_work/src/jury_judge.rs`).

## Escrowed orders (kind 2)

The contract does not interpret a listing `contentHash`. The seller
RECEIPT Statement for the order has as `body` the SHA-256 of what it
delivered, and bit 0 means the delivery is what `contentHash` names and
passes its sealed tests.

## Score challenges (kind 3)

A listing `claimHash` is the SHA-256 of its score claim: the hashed bytes
of a deterministic-mode engine receipt, the benchmark seal-set hash and
the score. Bit 0 means the run of the juror reproduces the digest of the receipt.
Results reproduce only within a CPU class, and the draw does not know a
the class of the machine: a juror that cannot run the claimed class commits nothing,
and a panel short of reveals fails.

## NEVL wallet records

For each work-contract event a machine is party to, the OS writes a NEVL
`wallet` record (kind 0x0601, little-endian):

    op u8, amount u128, counterparty u8[32], receipt u8[32], memo text

| Event | op | counterparty | receipt |
|---|---|---|---|
| `Purchased` as buyer, or a settled voucher this machine signed | 1 spent | listing or channel id | order or channel id |
| `buyEscrowed`, `post`, `contest`, `challengeScore` deposits | 2 escrowed | listing, order or bounty id | the same id |
| credit from a sale, a channel, a bounty, a jury seat or a pool | 0 earned | the paying listing, channel, bounty or jury id | that id |
| an escrow, deposit or channel remainder returned | 3 released | the id it was held under | the same id |
| `Slashed` naming this machine | 4 slashed | the address of the prover, left-padded | the machine id |

Amounts are NOX in wei.
