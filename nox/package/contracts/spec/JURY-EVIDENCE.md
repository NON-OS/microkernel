# What a juror re-runs

Status: DESIGNED. The contracts that seat a jury and count its votes EXIST in
this tree. The local procedure of the juror is TO BUILD in the agents. This
page fixes what that procedure reads and how its answer becomes the vote
bit. It uses these frozen interfaces:
- The engine receipt of Tide (`abi/engine.toml`, `receipt_v1`, deterministic
  mode, CPU class);
- the agents' sealed tests (`abi/task_graph.md`, `seal <path> <blake3>`);
- the event of the City log (`abi/event_log.md`, NEVL v1).

The jury contract never sees any of this. It counts commit-reveal bits
(`abi/NOX_WORK_V1.md` section 9). This page is what makes an honest bit
reproducible.

## Common rules

- A juror judges on its own machine, in a box, from artifacts it fetches by
  hash and checks before use. Anything whose hash does not match is
  treated as absent.
- A juror that cannot judge, for want of an artifact or of a CPU class,
  commits nothing. A missing vote is not counted. Fewer than three votes
  redraw the panel once and then fail, and a failed panel leaves the status
  quo: no slash, every deposit returned. Not knowing never punishes the
  accused.
- Every run a juror makes is written to its own NEVL log as a `test_run`
  (0x0201). That log, sealed after the run, is the account of the juror if its
  vote is ever questioned.

## Bounties (subject kind 1)

**The vault.** the hidden tests of the poster are an agent seal set: the `seal`
lines of a `nonos-taskgraph 1` file and the test files they name, packed as
one archive. The archive is encrypted with ChaCha20-Poly1305 under a fresh
32-byte `vaultKey`, with a zero nonce, used once per key. Then:
- `vaultHash` is the SHA-256 of the ciphertext;
- `vaultCommit = keccak256(abi.encode(VAULT_TAG, bountyId, vaultHash,
  vaultKey))` is what `post` records.
Until `openVault` publishes the key, the tests stay unseen. The ciphertext
can be shared freely before that.

**A claim.** The CLAIM Statement `body` is the SHA-256 of the solution: a
worktree archive the claimant serves by that hash.

**The juror procedure:**
1. Fetch the ciphertext. Check its SHA-256 against `vaultHash`, and check
   the commitment.
2. Decrypt, and check the BLAKE3 of every sealed file against its `seal` line.
3. For claim `i`, in claim order: fetch the solution by its hash and lay
   the sealed files over it at their paths. Run every sealed test in a box
   with no network and no writable path outside the worktree.
4. Set bit `i` when every sealed test passes.

The earliest passing claim wins (SPEC.md). A claimant cannot see the tests
before its claim is sealed by the deadline.

## Escrowed purchases (subject kind 2)

A listing `contentHash` is the BLAKE3 of the seal of the app set: the
sealed tests it was published with (E1, "apps: sealed-test hash"). The
the RECEIPT Statement of seller for the order has `body` = the SHA-256 of what
it delivered.

**The juror procedure:**
1. Fetch the delivery by that hash.
2. Fetch the seal set and check its BLAKE3 against `contentHash`.
3. Run the sealed tests against the delivery.
4. Bit 0 means the delivery passes.

## Score challenges (subject kind 3)

A pack `claimHash` is the SHA-256 of its score claim: the 288 hashed
bytes of a Tide `receipt_v1`, followed by the benchmark seal-set BLAKE3 and
the score as a u64. The receipt must say `mode = 1` (deterministic) and
names its `cpu_class`, `engine_version` and the model, fitted and adapter
hashes.

**The juror procedure:**
1. Fetch the claim, and check its SHA-256 against `claimHash`.
2. If its own kernel set cannot run the claimed `cpu_class`, or it lacks
   the claimed `engine_version`, commit nothing.
3. Fetch the pack and the benchmark by their hashes, and run the benchmark
   in deterministic mode at that class.
4. Bit 0 means its receipt `digest` equals those of the claim.

**Why the class matters.** Tide makes results reproducible only within a CPU
class. A juror on another class could honestly get different tokens and
vote that the score does not reproduce. Rule 2 above removes that juror
instead.

**The gap, recorded:** the draw does not yet know the class of each machine. A
pack scored at a rare class may find too few jurors able to judge it, and
then the panel fails. That protects the seller, but means its score cannot
be challenged. TO BUILD in a later version:
- a class field in registration, attested by the PCR state of the quote;
- a class-aware draw.

Until then, publishers are told to score packs at `scalar` (class 0) or
`x86_v2` (class 1), which every juror can run.

## What the NOX wallet writes to NEVL

The event log (`abi/event_log.md`) assigns the `wallet` kind (0x0601) to the NOX wallet:

    op u8, amount u128, counterparty u8[32], receipt u8[32], memo text

Each work-contract event the machine is party to becomes one record:

| Event | op | counterparty | receipt |
|---|---|---|---|
| `Purchased` as buyer, or a voucher this machine signed being settled | 1 spent | listing id or channel id | order id or channel id |
| `buyEscrowed`, `post`, `contest`, `challengeScore` deposits | 2 escrowed | listing, order or bounty id | the same id |
| credit received from a sale, a channel settle, a bounty, a jury seat or a pool | 0 earned | the paying listing, channel, bounty or jury id | that id |
| an escrow, deposit or channel remainder returned | 3 released | the id it was held under | the same id |
| `Slashed` naming this machine | 4 slashed | the address of the prover, left-padded | the machine id |

Amounts are NOX in wei. NEVL is little-endian (`abi/event_log.md`), unlike the contracts'
big-endian words. The memo names the contract call in plain words.
