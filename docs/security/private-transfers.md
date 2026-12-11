# Private NOX transfers without a relayer: a design

This page is for whoever reviews the shielded pool before it is built, and for
the release rows it answers: E-7 (STARK proofs verified on chain), E-11 (no
relayer, and what a direct submitter reveals), SC-7 (soundness of on-chain
verification) and SC-9 (the soundness target), in `docs/release/0.9.4/`. It
fixes the statement each proof carries, the pool contract, the gas path and
aggregation, with the gas each costs as measured, and states the leaks and
limits that remain. No production code implements it yet. The pool figures
come from a Vyper prototype described in "How the figures were measured".
The final proof layer is not built yet, so its size and execution gas come
from a model, and every table marks them as such.

**No relayer, ever.** The pool never needs a third party. A user can always
submit their own transfer as a batch of one, at about 1.5M gas with the
the model of final layer (section a). Self-submission reveals the paying address
and everything public about it (E-11, section b, path 3). Aggregators and
bundlers are optional and open to anyone, with no registration. They hold no
keys and cannot censor a user who submits alone. They cannot change, redirect
or take anything the proof binds: every byte of a transfer and the payee of
its tips. A transfer that goes through an aggregator or a bundler reveals no
address of those of the user. What remains is network timing, hidden by Tor or Nym,
and the public fields every transfer carries.

## The requirements

1. No trusted setup of any kind: no per-circuit ceremony, no universal SRS,
   not the Ethereum KZG ceremony. Every proof is hash-based and transparent.
2. No relayer, lander, sequencer or other operator is needed for any
   transfer, and none can be required later.
3. A target of under 600,000 gas per private transfer on Ethereum, intrinsic
   and calldata gas included, with the EIP-7623 calldata floor applied.
   Section a says exactly where it holds: per transfer, in batches of 3 to 6
   or more, with the modelled figures of the final layer.
4. No owner, pause, upgrade or setter; every parameter fixed at deployment,
   under the same rules as the NOX contracts in `nox/vyper`. Contracts in
   Vyper only.
5. At least 100 provable bits in every proof layer, commit phase counted.

## Where things stand

The production pool on Sepolia verifies a 37-limb STARK of about 95 KB per
spend. Its spends reach the chain through landers, Tor onion services that
take a fee and submit the transaction, and its withdrawals pass an
`AmountPolicy` whose guardian can pause them for up to 14 days
(`userland/shield_core/src/net/pools.rs`, `policy_paused.rs`). Both are
operators, so it meets neither requirement 2 nor requirement 4.

The v4 verifier in `nox/vyper` checks a 115,024-byte STARK for 14,302,344 gas
of execution plus 118,804 calldata bytes, at 80 provable bits (SC-7). A
transparent proof can be verified for far less only if it is built for the
EVM, and even then it stays large on the wire.

## (a) Proofs: transparent recursion, settled in batches

### The layers

All proof layers are written in NON-OS/STARKs, which owns the prover,
recursion, soundness parameters and the final verifier. This repository
owns the statement and the pool.

1. **Transfer proof.** A zero-knowledge STARK of the transfer relation
   (section c), made on the machine of the user. Its only public value is the
   transfer digest `d`.
2. **Aggregation.** A recursive STARK that verifies N ≥ 1 transfer proofs and
   exposes one aggregate digest `D` (below). Anyone can produce it from
   transfer proofs, which are zero knowledge, so the aggregator learns nothing
   that does not go on chain anyway.
3. **Final layer.** A STARK tuned for EVM cost: a small field with an
   extension for challenges, a high blowup with few queries, grinding,
   keccak256 Merkle trees with path sharing, and calldata kept small. Its
   verifier is a Vyper contract, pinned at deployment by code hash, as
   `NoxV4Verifier` pins its openings contract.

A batch of one is the same shape as any other batch, so a user who finds no
aggregator proves N = 1 alone and submits that.

### The statement

A transfer is a fixed-size record of 1,762 bytes: twelve words, `root`,
`nf0`, `nf1`, `cm0`, `cm1`, `cm2`, `fee`, `tip`, `asset`, `amount_in`,
`amount_out`, `counterparty`, followed by 1,378 bytes of note ciphertext. A
record deposits from its counterparty or pays out to it, never both. Its
digest is `d = keccak256(record)`. The transfer AIR computes `d` over the
record canonical byte encoding and exposes nothing else. The layout, its
checks and pinned vectors are `nox/vyper/src/shield_record.vy`,
`nox/vyper/tests/shield_record.py` and
`nox/vyper/tests/vectors/shield_record.json`.

The digest of a batch is

    h_0 = 0,  h_i = keccak256(h_{i-1} || d_i)
    D   = keccak256(chain_id || pool || h_N || gasbind || payee)

`gasbind` is keccak256 of the ERC-4337 gas words (`accountGasLimits`,
`preVerificationGas`, `gasFees`) on that path and zero on the direct path.
`payee` is the address that receives the tips of the batch. The pool recomputes
`D` from the transaction and calls `verify(proof, D)`, a static call that
touches no storage.

### Why one transfer cannot meet 600,000 alone

A transparent proof at 100 provable bits is tens of kilobytes. Its bytes are
hashes and field elements, almost all nonzero. Under EIP-7623 a transaction
pays at least 21,000 plus 40 gas per nonzero calldata byte. A 37 KB proof
therefore costs about 1.5M gas before anything executes. A better verifier
cannot change that; only sharing one proof among several transfers can.

The model of the final layer, from NON-OS/STARKs (Goldilocks with cubic-extension
challenges, keccak trees with a 16-root cap, radix-8 FRI, a final trace of
about 2^12 rows by 80 columns, ±30% until built):

| Rate | Queries | Grind bits | Proof bytes | Verifier execution |
|---|---:|---:|---:|---:|
| 2^-4 | 39 | 24 | ~78,000 | ~1.0M |
| 2^-8 | 18 | 30 | ~50,000 | ~540,000 |
| 2^-12 | 12 | 32 | ~42,000 | ~420,000 |
| 2^-16 | 9 | 32 | ~37,000 | ~350,000 |

### Gas per transfer, measured on the pool

Each cell is a whole transaction: the pool prototype settling N transfers,
with a proof of the model size in calldata and a stand-in verifier that
burns the execution gas of the model. Pool execution, calldata and the EIP-7623
floor are measured; the share of the verifier is that of the model. Each transfer here
withdraws to an address with no ETH, the most expensive case measured.

| Rate | N = 1 | N = 2 | N = 3 | N = 8 | N = 32 | Smallest N under 600,000 |
|---|---:|---:|---:|---:|---:|---|
| 2^-4 | 3,200,540 | 1,632,745 | 1,109,856 | 456,940 | 205,880 | 6 (587,468) |
| 2^-8 | 2,083,000 | 1,074,005 | 737,763 | 326,149 | 176,998 | 4 (569,410) |
| 2^-12 | 1,764,530 | 914,815 | 631,446 | 294,656 | 169,134 | 4 (489,807) |
| 2^-16 | 1,565,270 | 815,050 | 564,786 | 275,625 | 164,369 | 3 (564,786) |

Transfers that stay inside the pool cost slightly less: at rate 2^-16,
1,564,160 at N = 1, 251,740 per transfer at N = 8 and 129,687 at N = 32.
At N ≤ 6 the calldata floor sets the price. Without a proof, the work of the pool is 98,586 gas per transfer at N = 32.

Per transfer, the cost falls under 600,000 only in batches of at least 3 to
6 transfers, depending on the rate of the final layer. Even that holds only with
the final layer modelled proof size and verifier execution, which are
±30%. A user alone pays 1.5M to 3.2M. The final layer measured figures
replace the model in this table when NON-OS/STARKs ships the layer.

### What was ruled out

- **Pairing-based wraps** (Groth16, PLONK, fflonk). A Groth16 check on
  BLS12-381 measured 194,067 gas in this prototype, but every such system
  needs a ceremony or an SRS, which requirement 1 excludes.
- **EIP-4844 blobs for the proof.** A contract reads blob data only through
  the point-evaluation precompile, a KZG commitment over the Ethereum
  the SRS of the ceremony, which is excluded for the same reason. Blob data is also
  pruned after about 18 days, and ERC-4337 bundlers do not send type-3
  transactions.
- **Aggregation by a fixed party.** Section b makes aggregation open to
  anyone and never required.

## (b) No relayer

Whoever sends an Ethereum transaction pays from an account, and that account
is public. Three paths reach the pool. None needs a party the user must
trust, and the user can always use the third alone.

### 1. The pool as its own ERC-4337 account

The pool implements the ERC-4337 account interface for the canonical
EntryPoint v0.8. A batch is one UserOperation: `sender` is the pool, `callData`
carries the records and the payee, and `signature` carries the proof. Any
public bundler can include it and is paid by the EntryPoint from the pool
deposit. ERC-7562 forbids one address from being both a paymaster and a
sender (STO-040), so the pool pays as the sender, which is the role the
paymaster would otherwise fill. It stakes the EntryPoint amount bundlers
require (`MIN_STAKE_VALUE`, unstake delay at least one day) at construction.
No function unlocks the stake.

`validateUserOp`:

1. refuses any caller but the EntryPoint fixed at deployment;
2. requires the nonce key to be the top 192 bits of the first nullifier;
3. requires `callGasLimit` to be at least 95,000 plus 175,000 per transfer,
   the floor derived below, so execution cannot run out of gas;
4. requires the fees of the batch to cover the gas limits at `maxFeePerGas`;
5. checks every root is known, every nullifier is unspent and not already
   claimed in this transaction, and claims each in transient storage
   (EIP-1153), so a second operation in the same bundle spending the same
   note fails validation;
6. verifies the proof against `D`, with the gas words bound in `gasbind`;
7. pays the EntryPoint what it is missing, from the gas reserve, and
   lowers the reserve by that amount.

Validation writes no persistent storage other than the reserve. It does not
mark nullifiers, insert outputs or move shielded value; its claims live in
transient storage and end with the transaction. Execution marks the
nullifiers spent, inserts the outputs, records the root, logs the records,
moves the fees of the batch from shielded value into the reserve, and makes the
payouts. A payout gets bounded gas (2,300 for ETH, a fixed limit for the
token); one that fails is credited to the recipient, so no recipient can make
execution revert.

**Why the gas words are in the proof.** Nothing signs a UserOperation; the
proof is its only authorisation. A bundler could otherwise lower
`callGasLimit` so that execution fails after the fee was taken. The prototype
refuses an operation whose gas word changed after proving.

**The invariant: the execution of a validated operation cannot fail.** This
matters because validation consumes the nonce of the operation, key `nf0` at
sequence 0. If execution then failed, the notes would keep their value, but
the first note could never again lead a UserOperation. It would stay
spendable directly or in another position of a batch. Letting it retry at a
later sequence would instead let one proof replay and draw a prefund from the
reserve each time. So execution is made unable to fail:

- Every way execution can spend gas is bounded:
  - two nullifier writes, one frontier insertion, one log of the record and
    one payout per transfer;
  - one root per batch;
  - a payout forwards at most 2,300 gas for ETH and 60,000 for the token.
    An ERC-20 transfer to a new holder measured 23,207. A payout that fails
    is credited to the recipient, at most one more storage write.
- The floor comes from the worst cases measured over every combination of:
  - tree states that make insertion walk the full frontier, or the root read
    all 30 nodes;
  - ETH payouts that create accounts;
  - a token that burns its whole 60,000 and fails.

  Worst execution measured 240,823 at N = 1, 409,187 at N = 2, 555,019 at
  N = 3, 1,331,371 at N = 8 and 4,888,069 at N = 32. The floor,
  95,000 + 175,000 N, is at least 10% above each.
- The test of the prototype runs those worst cases through the real EntryPoint
  with `callGasLimit` exactly at the floor, for N = 1, 2, 3, 8 and 32. Every
  batch executes: all nullifiers are spent and every output is inserted. One
  gas below the floor is refused at validation.

The assets of the pool are fixed at deployment (ETH and NOX), so the token bound
is a margin, not a defence against an unknown token. A future fork that
reprices storage or calls by more than the margin of the floor could break the
invariant. Since the pool is immutable, that is a risk to watch (R-8).

**The gas reserve.** Prefunds are paid from a reserve tracked apart from
shielded value. The deployer seeds it, each executed batch adds its fees, and
EntryPoint refunds return to it. The reserve has no owner and no withdrawal
path. If an execution failed in a misconfigured pool, the reserve would pay
that operation gas once. Shielded value, nullifiers and the tree would stay
as they were.

The prototype tests this through the real EntryPoint, in three cases:

- **Normal operation.** The nullifiers are spent, and the fee moves from
  shielded value to the reserve.
- **Misconfigured pool.** A pool built with a floor too low to cover
  execution is unreachable for the deployed floor. It runs out of gas inside
  `execute`. Neither nullifier is spent, the tree count is unchanged, and
  shielded ETH (balance less reserve) is unchanged. The reserve alone paid,
  3,160,001 gwei.
- **Refused payout.** A payout to a contract that refuses ETH is credited, and
  the batch executes.

These tests land with the pool as `nox/vyper/tests/test_shield_reserve.py` and
`test_shield_floor.py`.

**What the floor costs a user.** the fees of a batch must cover its gas limits,
floor included, at `maxFeePerGas`. The EntryPoint charges only the gas used,
plus its penalty on unused execution gas, and refunds the rest to the
reserve. On this path a user therefore pays for the floor, not for typical
use; the difference funds later prefunds.

**The limit this path has today.** ERC-7562 caps a UserOperation validation
at 500,000 gas (`MAX_VERIFICATION_GAS`). Validation includes the proof check.
Measured:

| Rate | Validation, N = 1 | N = 8 | N = 32 |
|---|---:|---:|---:|
| 2^-4 | 1,179,476 | 1,227,657 | 1,392,811 |
| 2^-8 | 702,206 | 750,387 | 915,541 |
| 2^-12 | 577,712 | 625,893 | 791,047 |
| 2^-16 | 505,121 | 553,302 | 718,456 |

Every modelled final layer is over the cap. Public bundlers will not carry
these operations unless the verifier executes in about 330,000 gas at N = 1
and about 290,000 at N = 8. Of the validation total, the share of the pool is
about 155,000 at N = 1 and 7,000 for each further transfer, of which about
50,000 comes from the memory layout of Vyper around the proof. The pool share
can be reduced; the budget of the verifier is the requirement this design hands
to NON-OS/STARKs. Until a final layer meets it, the ERC-4337 path exists in
the contract but no public bundler will take it.

### 2. Permissionless aggregation

A user publishes a transfer package, the record and its transfer proof, on a
public channel reached over Nym or Tor. No registration exists, and any
channel that carries the package works. Anyone, a user included, can collect
N packages, prove the aggregate, and submit the batch:

- as a UserOperation through path 1, the pool paying, when within the cap; or
- directly, calling `settle` from their own account. The pool pays each
  transfer fee and tip to the payee bound in `D`, in the same transaction,
  so the submitter is repaid without trusting anyone.

What the aggregator learns: the records, which become public on chain, and
the time and network address at which each package arrived; Nym or Tor
hides the address. It cannot change a transfer, redirect a payout or take
the tips of another payee: every byte of a record is in its `d`, and `payee` is in
`D`. A competing aggregator that lands the same transfer first makes the
the batch revert of other on a spent nullifier. That risk falls on aggregators,
not users.

A user waits for an aggregator up to a deadline the wallet fixes (proposed:
ten minutes, the grid the current pool uses), then submits alone by path 1
or path 3.

### 3. Direct submission, and what it reveals (E-11)

A user can call `settle` with a batch of their own from any funded account.
Deposits always use this path, since the sender of a deposit is public by nature.
A direct submitter reveals:

- the sending address, its balance, nonce, funding history and every other
  transaction it has sent or will send;
- the gas price and timing it chose;
- its IP address to the RPC it used, unless it sends over Tor or Nym.

A wallet uses this path for deposits, and for transfers only when the user
chooses it after being told the above.

### What the other paths still reveal

| Leak | Why it remains | Mitigation |
|---|---|---|
| Submitter or package network address | it has to reach some node | Tor or Nym (`net.anon`), a fresh circuit per package |
| Timing | a deposit followed closely by a similar withdrawal links them; a batch shows its members were ready together | wallet delays, the fixed deadline grid |
| Public amounts at the boundary | deposits and withdrawals move public tokens | round amounts, split withdrawals |
| Fee and tip | public fields | the wallet quantises both |
| Which note was spent | not revealed | nullifiers are unlinkable to leaves |
| Asset and recipient inside the pool | not revealed | every record has one shape: 2 inputs, 3 outputs, the same ciphertext sizes |

**Liveness.** the owner of a note can spend one note in two batches. The second
reverts on a spent nullifier, at the cost of its submitter. On path 1 that costs
the reputation of the pool with bundlers that do not use revert-protected
submission; the contract cannot prevent it. If bundlers throttle the pool,
paths 2 and 3 remain.

## (c) Notes, nullifiers, the tree and the relation

**Hash.** Poseidon2 (Grassi, Khovratovich and Schofnegger, 2023) over the
transfer the field of AIR, with a 256-bit capacity and a distinct domain tag per
use. It commits notes and derives nullifiers inside the proof. The chain
never computes it: it stores commitments and nullifiers as 32-byte words.

**Keys.** A spending secret `sk` gives `nk = H_nk(sk)` and the owner tag
`pk = H_pk(nk)`. A separate X-Wing key pair receives ciphertexts. A full
viewing key is `nk` together with that key pair.

**Note.** `(v, a, pk, rho)`: value `v` in units, asset `a` (0 for ETH,
otherwise the token address), owner tag, random blinding `rho`.
`cm = H_cm(v, a, pk, rho)`, written on chain as 32 bytes in canonical
encoding.

**Values.** Every value, fee, tip and public amount is range-checked below
2^62 in the AIR. Two inputs then sum below 2^63, below the field modulus, so
conservation in the field is conservation in the integers. Amounts are
counted in a unit fixed per pool at deployment: 10^9 base units for ETH and
NOX. A note then holds up to about 4.6 * 10^9 tokens, at a precision of one
gwei of ETH. Deposits and withdrawals are exact multiples of the unit. A
deposit that is not a multiple is refused, not rounded. The wallet offers
only multiples and shows the remainder staying public before the user signs
(`nox/vyper/docs/specification.md`, "Amounts in the shielded pool"). NOX
the supply of v2 is fixed at deployment, and its constructor refuses a supply of
`2^61 * 10^9` base units or more (`MAX_SUPPLY` in `nox/vyper/src/NoxToken.vy`).
So the whole supply is below 2^61 units, and one note can hold all of it.

**Nullifier.** `nf = H_nf(nk, cm, position)`, the leaf position included.
Two notes with equal commitments at different positions have different
nullifiers, so a sender who repeats a commitment cannot make the second
unspendable. Each leaf has exactly one nullifier, which only the holder of
`nk` can compute. The AIR writes every public element in canonical form.
Without that check, one nullifier would have two byte encodings and could be
spent twice.

**The relation**, which the transfer AIR enforces:

- 2 inputs. Each is either a note with a valid path to `root`, an owner tag
  matching `nk`, and its nullifier as computed; or a dummy of value 0 with
  no path check and a nullifier from a random note.
- 3 outputs with their commitments: a payment output and two change
  outputs.
- At most two assets, the transfer asset and ETH. For each, the inputs equal
  the outputs plus the public withdrawal, plus for ETH the fee and the tip,
  minus any public deposit.
- `d` is keccak256 of the record exactly as the pool reads it.

A NOX payment spends a NOX note and an ETH note. It creates the payment, NOX
change and ETH change after fee and tip. An ETH payment uses the third output
as a zero note. The payment ciphertext is a 1,186-byte X-Wing blob
(ML-KEM-768 with X25519; `userland/shield_core/src/notes/README.md`). Each
change output is sealed to the outgoing key of the sender with
ChaCha20-Poly1305, 96 bytes, so every record carries 1,378 bytes of
ciphertext in one layout.

**The tree.** Keccak256, height 32, held on chain as a frontier of 30 nodes,
in the style of the Ethereum deposit contract. Each transfer inserts its
three commitments and a zero as one 4-leaf subtree, so the tree holds 2^30
transfers. A batch writes one frontier node per transfer, computes the root
once, and records it in `known[root]`. Roots never expire, so a proof made
against an older root stays valid, and concurrent transfers do not race.
Keccak costs about 36 gas per hash on chain and two paths of 32 keccak-f
permutations in the AIR. A Goldilocks Poseidon permutation measured 777,000
gas in Vyper (`kernel-profile-v2.md`).

**Double spend and front-running.**

- A nullifier is accepted once. It must be unspent and unclaimed. It is
  claimed before the proof is accepted and marked when the batch executes,
  so a batch naming one nullifier twice is refused. The prototype refuses a
  replayed transfer.
- `d` binds every byte of a record, and `D` binds the batch, chain, pool,
  gas words and payee. A copied proof can only make the same batch.

**What Lean proves.** FORMAL owns `formal/Formal/Nox/Shield*.lean`, which
builds on `verification/lean/Nonos/Stark/Pool.lean` and `NullifierSet.lean`.
Every statement is closed without placeholders or new axioms.

1. Conservation: for any witness satisfying the relation with values below
   2^62, per-asset input value equals output value plus withdrawal plus fee
   and tip minus deposit, as integers.
2. No double spend: over every trace of the operations of the pool, batches
   included, each nullifier is accepted at most once. Taking the nullifier as
   an injective function of (nk, cm, position) is a stated hypothesis, not an
   axiom. Under it, each leaf is spent at most once.
3. Solvency: over every trace, each asset the pool holds covers its unspent
   notes. The gas reserve is accounted apart from them, and a reverted
   execution moves no shielded value.
4. The frontier: the root computed after a batch equals the root of the full
   tree over the inserted leaves.

Lean does not prove that the AIR implements the relation. That is held by
differential vectors between the Rust relation, the AIR and a Python model.
It does not prove the soundness of the proof layers either, which is
NON-OS/STARKs' bound, at least 100 provable bits per layer.

## (d) No admin

The pool carries no owner, guardian, pause, upgrade proxy, `delegatecall`,
`selfdestruct` or setter. Fixed at deployment: the EntryPoint, the verifier
address and its code hash, the asset list (ETH and the NOX token), the unit,
the tree height, the stake, and the execution gas constants. The EntryPoint
v0.8 singleton has no admin either. The pool must pass `check_no_privilege.py`
and `check_reentrancy.py` with 0 findings, as the NOX contracts do.

This has costs. A bug in the relation, a proof layer or the pool cannot be
fixed in place; a corrected pool is a new deployment, and users move by
withdrawing and depositing again. The old design association-set registry
and amount policy are not carried over. A user who needs to show a
the history of transfer can disclose their viewing key, which needs no contract.

## How the figures were measured

The pool prototype is in Vyper 0.4.3 (the `compiler.lock` version), run on
py-evm Prague rules through titanoboa 0.2.8. EntryPoint v0.8 is deployed
from the bytecode of `@account-abstraction/contracts` 0.8.0.

- The prototype reads packed records in place, claims nullifiers in
  transient storage, inserts into the frontier and computes one root per
  batch.
- Proofs are random bytes of the size of the model, so their calldata is priced
  as a real proof would be: almost every byte nonzero.
- The stand-in verifier burns the execution gas of the model and touches no
  storage.
- Steady-state figures start from a tree of about 2^29 subtrees with 15
  frontier bits set.
- Totals are the larger of 21,000 plus 4 and 16 gas per byte plus execution,
  and the EIP-7623 floor.
- An earlier prototype in the same harness confirmed the frontier tree
  against a reference tree, the refusal of double spends, and the refusal of
  an edited gas word.

The harness lands with the pool as `nox/vyper/tests/test_shield_gas.py`.

## Remaining risks

| Id | Risk | Bound or mitigation |
|---|---|---|
| R-1 | A lone transfer costs 1.5M to 3.2M gas | aggregation: under 600,000 per transfer from N = 3 to 6, with the model of the final layer at ±30% |
| R-2 | No public bundler carries the pool until the verifier fits the 500,000 validation cap | the verifier budget handed to NON-OS/STARKs; paths 2 and 3 meanwhile |
| R-3 | Aggregators are optional, so a quiet pool has none | the user proves N = 1 alone; the cost is R-1 |
| R-4 | Proposals to raise the calldata floor further would raise every figure here | proof size is the lever; tracked with the final layer |
| R-5 | A relation, proof layer or pool bug cannot be patched | audits (E-10), differential vectors, the Lean model; a new pool otherwise |
| R-6 | Network and timing correlation | Tor or Nym, wallet delays, the deadline grid |
| R-7 | Bundler throttling after double-spend races | paths 2 and 3 |
| R-8 | A fork reprices gas beyond the margin of the execution floor, so an execution can fail and lock a note out of the bundler path | the floor 10% margin; the note stays spendable by paths 2 and 3; the reserve pays at most once per operation |

## Building it

One concern per commit, each with tests:

1. The relation and record format in Rust, with a Python model and test
   vectors handed to NON-OS/STARKs.
2. In NON-OS/STARKs, by its owner: the transfer AIR, aggregation and the
   final layer with its Vyper verifier, within the budget above.
3. The pool in Vyper, in modules of about 125 lines: account, records, tree,
   nullifiers, reserve, payouts. With `test_shield_gas.py`, invariant
   fuzzing, and the privilege and reentrancy checks.
4. The Lean statements of section c.
5. A local-fork end-to-end test: deposit, a batch by an aggregator, a lone
   transfer, and a withdrawal to an address with no ETH, with gas recorded
   against the tables above. The Sepolia transactions are prepared as a
   script and tested on the fork; deploying and sending them is the
   the decision of the deployer.
