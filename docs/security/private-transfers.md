# Private NOX transfers without a relayer: a design

This page is for whoever reviews the shielded pool before it is built, and for
the release rows it answers: E-7 (STARK proofs verified on chain), E-11 (no
relayer, and what a direct submitter reveals), SC-7 (soundness of on-chain
verification) and SC-9 (the soundness target), in `docs/release/0.9.4/`. It
chooses the proof system, the gas path, the note and nullifier scheme and the
contract rules, with the gas each choice costs as measured, and states the
leaks and trust that remain. No production code implements it yet; the
figures below come from a prototype described in "How the figures were
measured".

## The requirements

1. Each private transfer is verified on Ethereum in one transaction, under
   600,000 gas in total, intrinsic and calldata gas included.
2. No relayer, lander, sequencer or other operator is needed for any
   transfer, and none can be required later.
3. No owner, pause, upgrade or setter; every parameter is fixed at
   deployment, under the same rules as the NOX contracts in `nox/vyper`.
4. Soundness at the release target: at least 100 provable bits for the
   STARK, the weakest layer named, and the commit phase counted.

## Where things stand

The production pool on Sepolia verifies a 37-limb STARK of about 95 KB per
spend. Its spends reach the chain through landers, Tor onion services that
take a fee and submit the transaction, and its withdrawals pass an
`AmountPolicy` whose guardian can pause them for up to 14 days
(`userland/shield_core/src/net/pools.rs`, `policy_paused.rs`). Both are
operators, so that design cannot meet requirements 2 and 3.

Verifying a STARK directly on chain is too costly. The v4 verifier in
`nox/vyper` costs 14,302,344 gas for a 115,024-byte proof, calldata
excluded, plus 118,804 calldata bytes, and proves 80 bits (SC-7). The
kernel profile v2 (`kernel-profile-v2.md`) brings the STARK to 100 provable
bits at a larger proof. Neither comes within a factor of 20 of the budget.

## (a) Gas: a STARK wrapped by Groth16 over BLS12-381

### The pipeline

1. **Transfer STARK.** The wallet proves the transfer relation (section c)
   in an AIR over Goldilocks with Fp4 challenges, at the kernel profile v2
   point: rate 2^-6, radix-8 FRI, 27 queries and a 28-bit query grind,
   103.0 provable bits and 190 conjectured, with no fold or DEEP grind
   needed (`kernel-profile-v2.md`). Every figure of that point is an estimate
   until the Fp4 restatement in Lean exists, and this design inherits that
   condition. The proof is zero knowledge, blinded as the current prover
   blinds it, with its rank check.
2. **Shrink STARK.** A second STARK proves that the first verifies. Its
   Merkle trees and transcript use Poseidon2 over the BLS12-381 scalar
   field, so that the next step hashes natively. Its parameters meet the
   same 100-bit target.
3. **Groth16 wrap over BLS12-381.** A Groth16 proof that the shrink proof
   verifies. Its public input is the 256-bit statement digest (below), as
   two 128-bit limbs. The chain verifies this proof only.

The transfer AIR itself computes the statement digest, keccak256 over the
public fields, and exposes it as its only public value; the shrink STARK and
the wrap carry those bytes through unchanged. The chain recomputes the digest
from the transaction, so no circuit on the SNARK side computes keccak.

### Why Groth16, and why BLS12-381

| Verifier | Setup trust | Curve security | Gas |
|---|---|---|---:|
| v4 STARK, direct | none | hash-based, 80 bits today | 14,302,344 execution + 118,804 calldata bytes (measured, SC-7) |
| Groth16, BN254, 2 public inputs | per-circuit ceremony, 1 of N honest | about 100 to 103 bits after exTNFS (Barbulescu and Duquesne, 2019) | 196,508 execution, 222,680 as a transaction (measured) |
| Groth16, BLS12-381 (EIP-2537), 2 public inputs | per-circuit ceremony, 1 of N honest | about 117 to 120 bits | 194,067 execution, 223,055 as a transaction (measured) |
| PLONK (KZG), BLS12-381 | universal SRS, 1 of N honest | as above | at least 247,404 from the precompile schedule alone: a 2-pairing check (102,900) and an 18-point G1 MSM (144,504), before field arithmetic and calldata; no verifier measured |
| fflonk, BN254 | universal SRS, 1 of N honest | as BN254 | not measured; its pairing floor is 113,000 (2 pairings) and it inherits the level of BN254 |

Groth16 on BLS12-381 is the choice:

- **Gas.** It is the cheapest verifier measured, 194,067 gas, about 53,000
  below the floor any KZG PLONK verifier on the same curve can reach.
- **Security level.** At the same gas as BN254 it gains about 17 bits of
  curve security. BN254 at about 100 bits sits on the floor of the release with
  no margin; no pairing curve with an Ethereum precompile reaches 128 bits.
- **Mempool rules.** ERC-7562 (OP-062) allows precompiles `0x01` to `0x11`
  during ERC-4337 validation, which includes the EIP-2537 precompiles, so
  the proof can be checked where section b needs it checked.

**The setup.** Groth16 needs a ceremony for its one circuit. The pool is
immutable, so the circuit never changes after deployment and a per-circuit
ceremony is run once. Phase 1 is a public BLS12-381 powers-of-tau transcript
large enough for the wrap circuit; the Ethereum KZG ceremony, at 2^15 powers,
is too small. Phase 2 is an open ceremony in which anyone may contribute.
Both transcripts are published and checked by a verifier anyone can run, and
the verifying key the pool embeds is derived from them. The transcript
chosen, its size and its number of contributors are recorded with the key.
Soundness holds if one contributor in each phase destroyed their share. If
every contributor colluded, proofs could be forged and the pool drained;
nothing on chain can detect that. This is the largest trust assumption in
the design (R-1).

**What the check of the chain means.** A transfer is accepted when the Groth16
proof verifies. The error is at most the sum of the transfer those of STARK, the
shrink STARK and Groth16 knowledge-soundness error. Groth16 bound is
proved in the generic group and algebraic group models under BLS12-381
assumptions, a conjectured level of about 117 to 120 bits, not a provable
one in the sense of the STARK. Groth16 is not secure against a quantum adversary,
so neither is counterfeiting resistance. Privacy is: Groth16 is perfectly zero
knowledge, commitments and nullifiers are hash-based, and note ciphertexts use
X-Wing (ML-KEM-768 with X25519).

### Aggregation and blobs

One wrap could verify many transfers: N transfers per Groth16 proof would
cost about 122,639 + 194,000/N execution gas each (the per-transfer state cost
measured below, plus a share of the proof check). Collecting transfers into a
batch needs a coordinator who receives them and submits the batch, which is a
relayer under another name, and it changes the verifying key. The base design
does not aggregate. A transfer already costs 370,749 to 512,390 gas, within
the budget, so aggregation is not needed to meet it.

EIP-4844 blobs are not used. The proof is 512 bytes and costs about 8,200 gas
of calldata. Note ciphertexts in blobs would be pruned after about 18 days,
and a recipient offline longer would lose their notes. A blob also needs a
type-3 transaction, which ERC-4337 bundlers do not send.

## (b) No relayer: the pool pays its own gas

Whoever sends an Ethereum transaction pays for it from an account, and that
account is public. A user who submits a transfer from their own funded
address links the transfer to the history of that address. The design removes the
need for that address without adding an operator.

### The pool is its own ERC-4337 account

The pool contract implements the ERC-4337 account interface for the
canonical EntryPoint v0.8. A transfer is a `UserOperation` whose `sender` is
the pool, whose `signature` field carries the Groth16 proof, and whose
`callData` carries the public fields of the transfer. Any public bundler can
include it: bundlers take operations from the shared ERC-4337 mempool, are
paid by the EntryPoint, and need no relationship with the pool or the user.
None is trusted for soundness or privacy; each is one of many interchangeable
submitters.

The pool fills the role of a paymaster but is not a separate paymaster
contract. ERC-7562 forbids one address from being both a paymaster and a
sender (STO-040), and a separate paymaster would need a sender account per
user, deployed at the cost of the user. The pool as sender pays its own
`missingAccountFunds` from the ETH it holds.

`validateUserOp`, run by the EntryPoint before execution:

1. Refuses any caller but the EntryPoint fixed at deployment.
2. Decodes the transfer from `callData` and refuses an operation whose
   `nonce` is not `nf0` with its low 64 bits cleared. The key is the first
   nullifier top 192 bits and the sequence is 0, so the EntryPoint
   nonce check stops a second operation for that nullifier before execution.
3. Refuses an operation whose fee is less than
   `(verificationGasLimit + callGasLimit + preVerificationGas) * maxFeePerGas`.
   The fee is a public field of the proof, debited from the user shielded
   ETH inside the proof.
4. Computes the statement digest over the public fields, the chain id, the
   pool address and keccak256 of `accountGasLimits`,
   `preVerificationGas` and `gasFees`, and verifies the proof against it.
5. Marks both nullifiers spent, inserts the outputs, records the new root
   and logs the ciphertexts.
6. Pays the EntryPoint what it is missing.

Execution then does one thing, the public payout of a withdrawal.

**Why the gas fields are in the proof.** Nothing signs a UserOperation here;
the proof is its only authorisation. A bundler can edit any field not bound by
the proof. If `callGasLimit` were free, a bundler could lower it so that
execution runs out of gas after validation spent the nullifiers, and the
the notes of the user would be lost. Binding the three gas words removes that: the
prototype refuses an operation whose `callGasLimit` was lowered after
proving. All state changes other than the payout happen in validation, so
execution has nothing to fail but the payout.

**Fees.** The fee covers the gas limits at the chosen `maxFeePerGas`. The
part the EntryPoint refunds stays in the EntryPoint deposit of the pool and
prefunds later operations, so their missing funds are smaller. The fee each
user pays is still debited in full. This reserve has no owner and no
withdrawal path; it can only prefund transfers. A wallet keeps the overpayment
small by setting limits close to the measured use. Gas use is almost fixed,
because the proof check dominates it.

**Stake.** Bundlers accept many operations from one sender only from a staked
entity (ERC-7562 SREP-040, UREP-010). The constructor stakes the EntryPoint
amount public bundlers require (`MIN_STAKE_VALUE`, about USD 1,000 in ETH per
ERC-7562, with an unstake delay of at least one day). The pool has no
function that calls `unlockStake`, so the stake is locked permanently.

The other validation rules of ERC-7562 hold: the pool touches only its own
storage, reads no environment opcode (`TIMESTAMP`, `GASPRICE`, `BASEFEE`),
calls only precompiles and the EntryPoint, and stays below
`MAX_VERIFICATION_GAS` (500,000): a whole operation, EntryPoint included,
measured 402,409 to 454,694 execution gas, of which validation is a part.

### EIP-7702

EIP-7702 lets an externally owned account run contract code, but its
transaction still needs a funded sender. It adds no way to pay gas without a
funded account, so the design does not use it.

### The direct path, and what it reveals (E-11)

`transact` can be called by anyone, with a proof whose gas words are zero.
Deposits always use it, since the address of the depositor is public by the nature
of a deposit. It also lets the pool work if no bundler will include its
operations. A direct submitter reveals:

- the sending address, its balance, its nonce, its funding history and every
  other transaction it has sent or will send;
- the gas price and timing it chose;
- its IP address to the RPC it used, unless it sends over Tor or Nym.

A wallet uses the direct path for deposits, and for transfers only when the
user chooses it after being told the above.

### What the ERC-4337 path still reveals

| Leak | Why it remains | Mitigation |
|---|---|---|
| The IP of the submitter to the bundler or RPC | the operation has to reach some node | send over Tor or Nym (`net.anon`), a fresh circuit per operation |
| Timing | a deposit followed closely by a withdrawal of a similar amount links them | wallet delays and fixed-grid scheduling; anonymity set is every note in the pool |
| Public amounts at the boundary | deposits and withdrawals move public tokens | round amounts; split withdrawals |
| Fee and gas-limit choice | fields are public | the wallet uses one fixed set of limits and quantises `maxFeePerGas` |
| Which operation spent which note | not revealed | nullifiers are unlinkable to leaves |
| The transfer asset and recipient inside the pool | not revealed | every transfer has the same shape: 2 inputs, 3 outputs, the same ciphertext sizes |

A further limit is liveness, not privacy. The owner of a note can spend the same
note twice, once directly and once as a UserOperation already in the mempool.
The operation then fails after a bundler simulated it. That costs the attacker
a direct transaction (about 370,000 gas) and their own note. It can damage
the ERC-7562 reputation of the pool with bundlers that do not use revert-protected
submission. The contract cannot prevent it. If bundlers throttle the pool,
the direct path remains (R-4).

## (c) Notes, nullifiers, the tree and the relation

**Hash.** Poseidon2 (Grassi, Khovratovich and Schofnegger, 2023) over
Goldilocks, width 12, capacity 4 (256 bits, a 128-bit generic bound), with a
distinct domain tag per use. It is native to the transfer AIR. The SNARK side
never computes it: the wrap verifies a STARK, and the only hash the wrap
computes natively is Poseidon2 over the BLS12-381 scalar field, in the shrink
the commitments of the proof.

**Keys.** A spending secret `sk` gives `nk = H_nk(sk)` and the owner tag
`pk = H_pk(nk)`. A separate X-Wing key pair receives ciphertexts; a full
viewing key is `nk` together with it.

**Note.** `(v, a, pk, rho)`: value `v` in units, asset `a` (0 for ETH,
otherwise the token address), owner tag, 4-element random blinding.
`cm = H_cm(v, a, pk, rho)`, 4 Goldilocks elements, written on chain as 32
bytes, 8 per element, each element below p.

**Values.** Every value, the fee and each public amount is range-checked
below 2^62 in the AIR. Two inputs then sum below 2^63 < p, so conservation in
the field is conservation in the integers. Amounts are counted in a unit
fixed per pool at deployment (proposed: 10^9 base units for ETH and NOX). A
note then holds up to about 4.6 * 10^9 tokens, at a precision of one gwei of
ETH. Deposits and withdrawals are exact multiples of the unit.

**Nullifier.** `nf = H_nf(nk, cm, position)`, the leaf position included.
Two notes with equal commitments at different positions have different
nullifiers, so a sender who repeats a commitment cannot make the second
unspendable. Each leaf has exactly one nullifier, which only the holder of
`nk` can compute. The AIR writes every public element in canonical form
(each 64-bit limb below p). Without that check, one nullifier would have two
byte encodings and could be spent twice.

**The transfer relation**, which the AIR enforces:

- 2 inputs. Each is either a note with a valid path to the public root, an
  owner tag matching `nk`, and its nullifier as computed; or a dummy of value 0
  with no path check and a nullifier from a random note.
- 3 outputs with their commitments: a payment output and two change outputs.
- At most two assets: the transfer asset `A` and ETH. For each, the inputs
  equal the outputs plus the public withdrawal plus, for ETH, the fee, minus
  any public deposit.
- The statement digest is keccak256 of the chain id, the pool, the root, both
  nullifiers, the three commitments, the fee, the public asset, amount in,
  amount out, recipient or depositor, keccak256 of the ciphertexts and the gas
  binding.

A NOX payment spends a NOX note and an ETH note. It creates the payment, NOX
change and ETH change after the fee. An ETH payment uses the third output as
a zero note. The payment ciphertext is a 1,186-byte X-Wing blob
(`userland/shield_core/src/notes/README.md`). Change is sealed to the outgoing key of the sender with ChaCha20-Poly1305, 96 bytes each, so every transfer
carries 1,378 bytes of ciphertext in the same layout.

**The tree.** Keccak256, height 32, held on chain as a frontier of 30 nodes,
in the style of the Ethereum deposit contract. A transfer inserts its three
commitments and a zero as one 4-leaf subtree, so the tree holds 2^30
transfers. Each insertion writes one frontier node, recomputes the root from
the frontier, and records the root in `known[root]`. Roots never expire. A
proof made against any earlier root stays valid, which removes the race
between concurrent transfers. Keccak is costly in a SNARK but costs little
in the transfer AIR: two paths of 32 keccak-f permutations each. On chain it
costs about 36 gas per hash; a Goldilocks Poseidon permutation measured
777,000 gas in Vyper (`kernel-profile-v2.md`). The insertion and root cost
37,481 gas, and recording the root 22,170.

**Double spend and front-running.**

- A nullifier is accepted once: `spent[nf]` is checked and set in the same
  step, for both inputs in turn, so a transfer that names one nullifier twice
  is refused. The prototype refuses a replayed transfer.
- The digest binds every effect: amounts, recipient, ciphertexts, gas words,
  chain and pool. A copied proof can only make the same transfer.
- A front-runner that submits the operation of a user first executes the same
  transfer. The digest of a deposit binds the depositor, so a copy from another
  address fails.

**What Lean proves** (FORMAL, `formal/Formal/Nox/Shield*.lean`, building on
`verification/lean/Nonos/Stark/Pool.lean` and `NullifierSet.lean`), every
statement closed without placeholders or new axioms:

1. Conservation: for any witness satisfying the relation with values below
   2^62, per-asset input value equals output value plus withdrawal plus fee
   minus deposit, as integers.
2. No double spend: over every trace of the operations of the pool, each nullifier
   is accepted at most once. With the nullifier taken as an injective function
   of (nk, cm, position), a stated hypothesis rather than an axiom, each leaf
   is spent at most once.
3. Solvency: over every trace, the ETH held by the pool plus its EntryPoint
   deposit is at least the ETH in unspent notes, and the balance of each token is
   at least its unspent notes. The fee is at least the prefund paid.
4. The frontier: the root recomputed after each insertion equals the root of
   the full tree over the inserted leaves.

Not proved in Lean: that the AIR implements the relation, which is held by
differential vectors between the Rust relation, the AIR and a Python model;
and the soundness of STARK, recursion and Groth16, which are assumptions stated
above.

## (d) No admin

The pool and its verifier carry no owner, guardian, pause, upgrade proxy,
`delegatecall`, `selfdestruct` or setter. Fixed at deployment: the EntryPoint
address, the Groth16 verifying key (constants in code), the asset list (ETH
and the NOX token), the unit, the tree height and the stake. The EntryPoint
v0.8 singleton has no admin either. The pool passes `check_no_privilege.py`
and `check_reentrancy.py` with 0 findings, as the NOX contracts do.

This has costs. A bug in the circuit or the contract cannot be fixed in
place; a corrected pool is a new deployment, and users move by withdrawing
and depositing again. The old design association-set registry and amount
policy are not carried over. A user who needs to show a transfer history
can disclose their viewing key, which needs no contract.

## How the figures were measured

A prototype pool in Vyper 0.4.3 (the `compiler.lock` version), run on
py-evm Prague rules through titanoboa 0.2.8, with EntryPoint v0.8 deployed
from the bytecode of `@account-abstraction/contracts` 0.8.0. Groth16 proofs
are produced from a key whose trapdoor the test knows (the zero-knowledge
simulator). The pairing check therefore runs on valid proofs, and tampered
proofs are refused. Tree roots are checked against a reference tree.
Steady-state figures start from a tree of about 2^29 subtrees with 15 frontier
bits set. Totals include the 21,000 intrinsic gas and calldata at 4 and 16
gas per byte; the EIP-7623 floor is below each total. Totals vary by about 50
gas with the zero bytes in random fields. The harness lands with the pool as
`nox/vyper/tests/test_shield_gas.py`.

| One private transfer | Calldata bytes | Gas |
|---|---:|---:|
| Direct `transact` | 2,404 | 370,749 |
| Through the EntryPoint, a bundler paying | 2,916 | 459,769 |
| Through the EntryPoint, ETH withdrawal to an address with no ETH | 2,916 | 465,398 |
| Worst case measured: empty EntryPoint deposit (prefund paid) and ETH payout creating an account | 2,916 | 512,390 |
| The same with an ERC-20 payout to an address with no balance | 2,916 | 504,122 |

Execution of the direct transfer, 316,637 gas, by part: proof check 193,998;
two nullifiers 44,664; tree insertion and root 37,481; root record 22,170;
ciphertext log 15,073; decoding and digest the rest. The worst case leaves
87,610 gas under the budget.

## Remaining risks

| Id | Risk | Bound or mitigation |
|---|---|---|
| R-1 | Every Groth16 ceremony contributor colludes; proofs are forged | 1-of-N in each phase, open participation, published transcripts |
| R-2 | Soundness is not post-quantum | inherent to any pairing verifier; privacy is post-quantum |
| R-3 | BLS12-381 at about 117 to 120 bits, below the 128-bit conjectured target | no precompiled curve reaches 128; the target applies to the STARK layers |
| R-4 | Bundlers throttle or refuse the pool | the direct path, with its leaks; revert-protected submission by bundlers |
| R-5 | A circuit or contract bug cannot be patched | audits (E-10), differential vectors, Lean model; a new pool otherwise |
| R-6 | Network and timing correlation | Tor or Nym, wallet delays, fixed fee grid |
| R-7 | The Groth16 wrap needs desktop-class memory and time to prove | measured when built. Proving can be delegated without exposing the witness, since the transfer STARK is zero knowledge; the delegate sees only what goes on chain |

## Building it

One concern per commit, each with tests:

1. The relation in Rust, with a Python model and differential vectors.
2. The transfer AIR and prover, and the shrink STARK, in NON-OS/STARKs.
3. The Groth16 wrap circuit and the ceremony tools.
4. The pool in Vyper (account, tree, nullifiers, payout), split into modules
   of about 125 lines, with `test_shield_gas.py`, invariant fuzzing and the
   privilege and reentrancy checks.
5. The Lean statements of section c.
6. A local-fork end-to-end test: deposit, transfer through a bundler, and
   withdrawal to an address with no ETH, with gas recorded. The Sepolia
   transactions are prepared as a script and tested on the fork; deploying
   and sending them is the decision of the deployer.
