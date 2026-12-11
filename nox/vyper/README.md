# nox/vyper

The NOX contracts in Vyper: the product. This page is for someone building,
testing or checking them. The Solidity contracts in `nox/package` are the
reference behaviour and test oracle; the specification is the Lean module
`formal/Formal/Nox`, written first.

Nothing here is deployed on any network, and nothing here has been audited.

For review: `docs/specification.md` (what each contract does),
`docs/threat-model.md` (trust assumptions, adversaries, defences),
`docs/economics.md` (fees, bonds, slashes, stakes, gas) and
`docs/audit-scope.md` (files, questions, materials, exclusions),
`docs/submitters.md` (what each call makes public) and `docs/gas.md` (the gas
of every user-facing call). `tools/check_old_token.sh`
confirms the old token upgrade powers against a chain and a local fork.

## Contract size

`tests/test_size.py` fails when the deployed code of a contract passes the
24,576-byte limit of EIP-170. Deployed code is the runtime code followed by
the immutable data the constructor writes, and the limit counts both; an
earlier version of the test counted runtime code alone. NoxWorkSettlement,
compiled with `# pragma optimize codesize`, is 23,219 + 256 = 23,475 bytes,
1,101 under the limit; NoxMachineBond 17,655; NoxJury 16,412. The next feature the
settlement needs moves disputes and bounties into a contract of their own
rather than spend that margin.

## What the contracts fix in code

- No owner, admin, timelock, guardian, pause, proxy, `selfdestruct` or
  delegate call. Every parameter is a constant or an immutable set at
  construction. A new version is a new deployment; the old one keeps every
  balance.
- The fee is 10% of each payment. Of the fee: 50% to the work pool (bonded
  machines, by verified work), 20% to the creator pool (by verified
  install), 30% to the address of the team, which only receives.
- Payouts are pulled. The cap on held funds doubles each whole year from
  deployment up to a ceiling, by time alone.

## The token

The set runs on $NOX (`0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA`), passed
to each contract that holds it as a constructor immutable; it deploys no
token of its own. The earlier `NoxToken.vy` is kept only as a test fixture,
`tests/harness/plain_token.vy` (a plain ERC-20 with $NOX supply for the
local-node tests); `NoxClaim.vy` and `tools/snapshot_root.py` are deleted.
The fork tests run on the live token, and every transfer into a contract of
the set is measured as received (`nox_flow.vy`).

## Layout

| File | Role |
|---|---|
| `compiler.lock` | the compiler, pinned by wheel hash |
| `src/fee_split.vy` | the fee and its three parts |
| `src/nox_flow.vy` | token pulls that must arrive whole, and sends |
| `src/settle_ledger.vy` | credit, held funds, pools, the cap schedule |
| `src/settle_pools.vy` | credit withdrawal, pool claims and rolls |
| `src/settle_listings.vy` | signed listings backed by stake locked from the bond |
| `src/settle_orders.vy` | paid and escrowed purchases: buy, confirm, collect |
| `src/settle_channels.vy` | pay-per-use channels: open, top up, settle vouchers, close |
| `src/settle_channel_views.vy` | the channel reads the OS makes, under the reference names |
| `src/channel_vouchers.vy` | the meter voucher, its EIP-712 hash and signer |
| `src/eip712_sig.vy` | EIP-712 domain and signature recovery, high s refused |
| `src/NoxJury.vy` | juries of five bonded machines: the modules below, initialised once |
| `src/jury_state.vy` | panels, decisions, appeal deposits; the paired settlement and clients |
| `src/jury_draw.vy` | opening a panel; drawing five distinct jurors by bond weight |
| `src/jury_votes.vy` | commit-reveal votes by the operator of each juror |
| `src/jury_seats.vy` | the three-vote outcome; losers forfeit seat locks to keepers |
| `src/jury_verdict.vy` | draw, resolve, redraw without quorum, report the verdict |
| `src/jury_appeal.vy` | appeal with five seat locks, finalise, withdraw credit |
| `src/INoxJuryBond.vyi`, `src/IVerdictSink.vyi` | what the jury calls on the bond and on its opener |
| `src/settle_disputes.vy` | contested deliveries and score challenges; the jury fee paid to the winning jurors |
| `src/settle_bounties.vy` | bounties with a hidden test vault: post, claim, open the vault |
| `src/settle_bounty_close.vy` | the verdict callback, a won, unmet, void or lapsed bounty |
| `src/INoxJuryOpen.vyi` | the jury function the settlement calls |
| `src/v4_header.vy` | the first checks of a `nox_verify` v4 proof: length, header, parameter id, public words; verifies no proof by itself |
| `src/v4_decode.vy` | the format-7 layout of a `nox_verify` v4 proof, read in place from calldata: every count bounded by the bytes left, every field word below p, every byte consumed; returns offsets, verifies no proof by itself |
| `src/v4_merkle.vy` | the shared-path walk of format 7: the root of one tree from its opened leaves and the sibling stream read in place from calldata, as v4 `merkle::multi::expand`; the leaf hashes at the attestation statement widths |
| `src/v4_trees.vy` | every value a v4 attestation proof opens (each FRI fold group, the region and permutation columns, the composition value, the periodic row) checked under its committed root at given query positions; verifies no proof by itself |
| `src/v4_transcript.vy` | the format-7 transcript of a v4 attestation proof, read from calldata: every absorb, grind and exact draw of the docs/17 of v4 in order, giving beta, gamma, alpha, z, the 89 DEEP coefficients, the fold challenges and the 26 query positions; verifies no proof by itself |
| `src/v4_fri.vy` | the radix-8 FRI query checks of a v4 attestation proof: the fold group of each query, read from calldata, folded three halvings per layer under beta, beta^2, beta^4 at the coset points of the layer, equal to its slot in the group of the next layer or to the final polynomial at the final point of the query; one inverse per query and layer, the slots' points stepped by an eighth root of unity; verifies no proof by itself |
| `src/v4_deep.vy` | the DEEP consistency check of a v4 attestation proof: at each query the DEEP combination of the row, the composition value and the periodic row, read from calldata, equals the value FRI layer zero opens there; the mask pair of v4 (column 32 of the frame zero, its coefficient X times column those of 31); the sum regrouped and cross-multiplied, with no inverse; the value of the composition at z taken as given; verifies no proof by itself |
| `src/v4_program.vy` | the attestation program image, read from calldata and held to the statement pins of the keccak256 v4, then run as v4 `ProgramAir::eval`: constants, inputs (frame, periodic claims, challenge lanes), additions, subtractions and products |
| `src/v4_compose.vy` | the composition value at z, as v4 `compose_ext`: the transition outputs times the exempt factor over z^t - 1, and each boundary over the point of its row, batched by the powers of alpha; the 17 denominators inverted together with one exponentiation; verifies no proof by itself |
| `src/NoxV4Verifier.vy` | a verifier of v4 attestation proofs, as `nox_verify::verify`: header, words, decoding, transcript and grinds, composition from the pinned image, DEEP, and through `NoxV4Openings` (an address fixed at deployment, whose code hash must equal the pinned `OPENINGS_CODEHASH`) the Merkle openings and FRI folds; reverts on any proof it refuses. `RELEASES_FUNDS` follows from `PROVABLE_BITS` (78, the round errors summed) and `FUNDS_THRESHOLD_BITS` (100), not from a switch: below the release 100 (SC-7, SC-9) it is False, so no NOX contract may move funds on its answer, and a verifier of a point at 100 bits or more would release funds from its deployment. No owner, no state |
| `src/NoxV4Openings.vy` | the openings half: the Merkle openings and the FRI folds for a layout the verifier decoded, rebased to the calldata of this call (`v4_decode._rebase`) |
| `src/bond_reward.vy` | the machine bond slash-share accounting with the rounding `formal/Formal/Nox/Reward.lean` proves never owes more than it set aside: the share of a distribution set aside rounded up and never above its pot, the debt of a machine rounded up, a harvest rounded down |
| `src/bond_tpm.vy` | a TPM 2.0 quote (TPMS_ATTEST) read as the QuoteParser of the reference reads it, and checked: its extraData against the challenge, its PCR selection and digest against the image of a release id, its signature by the attestation key through P256VERIFY (EIP-7951, 0x100) |
| `src/bond_draw.vy` | the jury draw weights by machine slot: a Fenwick tree over 2^20 slots, as the DrawTree of the reference; adding, removing and sampling by weight each at most 21 storage operations |
| `src/NoxReleaseRegistry.vy`, `src/registry_*.vy` | release digests anchored on chain and attested by bonded machines that rebuilt them (E-6): a release counts once three independent attesters' windows pass unchallenged, or a jury upholds it, and is withdrawn only by a challenge the jury finds proves it does not reproduce, which slashes its attesters. No owner, pause or fee setter: the jury fee and stake are fixed at deployment. Pull payouts only |
| `src/NoxMachineBond.vy`, `src/bond_state.vy`, `src/bond_admit.vy`, `src/bond_exit.vy`, `src/bond_slash.vy` | the machine bond (E-1): one TPM, one machine, registered with a quote signed by a P-256 attestation key enrolled under roots fixed at deployment, answering a challenge bound to a recent block, this chain, this bond, the machine and its operator, folded by BLAKE3 with the capsule registry root, the release set and the DMA posture as a NØNOS kernel folds them (`src/security/attest_doc/binding.rs`, nonos.attest.bind.v4), refused unless device DMA is confined (a known IOMMU, 1 to 4, enforcing, no unconfined grant and no device left in an identity domain, the definition of the kernel) by `NoxQuoteCheck` at a pinned code hash, the posture recorded in an event, while running a release the registry reports reproduced, a release being the measured image with the set of capsules it runs (`release_set.rs`), so a capsule missing, extra or changed is another release; exit in 21 days; equivocation and contradiction provable by anyone from EIP-712 statements; slashes by lockers only, forfeits by the jury only; no owner, pause, release admin or setter, the cap doubling yearly by time alone; up to four genesis releases named at deployment count, with no anchor, for 180 days only, so the first machines can bond and attest the releases after them. NOX must be a plain fixed-supply ERC-20: `solvent()` says whether the balance of the bond covers bonds, credits, reserved and carried, and no new bond is taken when it does not. 17,655 bytes deployed |
| `src/bond_blake3.vy` | BLAKE3 of one chunk (up to 1024 bytes), G written out on sixteen local words: its gas measured on the kernel 126-byte v4 binding |
| `src/NoxQuoteCheck.vy` | the quote check of the bond as its own stateless contract: the DMA judgment, the BLAKE3 binding and the TPM quote and P-256 check; the bond takes only this code, by its pinned hash (`QUOTE_CHECK_CODEHASH`). 7,984 bytes |
| `src/INoxMachineBond.vyi` | the bond functions the settlement calls |
| `src/NoxWorkSettlement.vy` | the settlement contract: the modules above, initialised once |
| `tools/gen_bytecode.py` | writes the bytecode of the symbolic suite from the pinned compiler; `--check` in CI |
| `tools/run_halmos.sh` | the halmos checks that finish in seconds, each required to pass; run in CI |
| `symbolic/` | halmos checks of the compiled bytecode (forge project, no dependencies) |
| `tools/check_no_privilege.py` | fails on any privileged or upgrade path |
| `tools/check_reentrancy.py` | fails on an external that reaches an external call without `@nonreentrant` |
| `tests/harness/` | test-only contracts: the modules initialised, a token, a bond, a verdict sink |
| `tests/spec.py` | the Lean specification as a Python oracle |
| `tests/vouchers.py` | signs vouchers as the meter does (EIP-712) |
| `tests/reference.py` | the Solidity reference deployed from its forge artifact, fee fixed at 10% |

## Build and test

```sh
cd nox/vyper
pip install --require-hashes -r compiler.lock
pip install -r tests/requirements.txt
python3 -I tools/check_no_privilege.py src/*.vy
python3 -I tools/check_reentrancy.py src/*.vy
python3 -m pytest -q -p no:cacheprovider tests
```

`test_differential.py` needs the reference built first
(`cd nox/package/contracts && python3 -I tools/fetch_deps.py && forge build
--no-lint`); without the artifact it is skipped, and CI does not build it
yet.

CI runs the same steps in `.github/workflows/nox-vyper.yml`.

## Why the seq of a voucher is not checked

A voucher signs a cumulative total the payer authorises, and a settlement
pays only the excess of that total over what the channel has already
settled, never more than was deposited. An old, repeated or reordered
voucher therefore pays nothing, whatever its `seq`. `seq` and `usageRoot`
are signed so the receipt chain of the meter can cite the exact voucher; the
reference contract does not check `seq` either, and a check on it would
protect no wei that the cumulative rule does not already protect.

## Deployment

The deployer alone deploys; this repository never sends a transaction.
`tools/deploy_plan.py CONFIG.json > PLAN.json` plans the whole set from a
configuration. The configuration gives:

- the deployer address and next nonce;
- the token: $NOX, `0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA` on mainnet,
  which the plan reads for 18 decimals and a supply below 2^61 · 10^9 base
  units (NOX Shield record bound). The set deploys no token of its own;
- the treasury and team addresses;
- the TPM enrolment roots;
- each genesis release published PCR selection hash and PCR digest;
- the amounts and caps.

The tool works in four steps:

1. It compiles every contract with the pinned vyper and refuses if a pinned
   code hash differs: NoxV4Openings in the verifier, NoxQuoteCheck in the
   bond.
2. It computes each genesis release id as keccak256 of the image tag, the
   SHA-256 of the PCR selection and the PCR digest, which anyone can
   recompute from the published image.
3. It predicts every address from the nonces of the deployer and builds the
   seven transactions in order: openings, verifier, quote check, bond,
   settlement, jury and registry, the bond and settlement holding $NOX.
4. It sends them in a local EVM and runs the self-check.

The deployer sends the seven transactions as planned, from that address
and those nonces, and then runs `deploy_plan.self_check(PLAN)` read-only
against the chain. It confirms that each address holds the planned runtime
code, followed only by its immutable data. It also reads back every
pairing and parameter: 23 checks, the token decimals and supply bound
and the verifier `RELEASES_FUNDS` False among them. A nonce spent elsewhere first, or other code at a
planned address, fails it (`tests/test_deploy_plan.py`, local EVM only).

## Symbolic checks

```sh
cd nox/vyper/symbolic
HALMOS_ALLOW_DOWNLOAD=1 halmos --solver bitwuzla --solver-timeout-assertion 0 \
  --function check_split
halmos --function check_split_is_lean_parts
halmos --function check_cap
halmos --function check_no_caller --storage-layout generic
```

Run with halmos 0.3.3, forge 1.8.6 and solc 0.8.31 on the bytecode in
`symbolic/src/VyperBytecode.sol`. Path counts vary by one or two between
runs. For every input:

| Check | Result | Lean theorem |
|---|---|---|
| `check_split_sum` | passed, 4 paths | `split_sum` |
| `check_split_team` | passed, 6 paths, 142 s | `team_bounds` |
| `check_split_creators` | passed, 7 paths, 208 s | `creators_bounds` |
| `check_split_is_lean_parts` | passed, 5 paths: the bytecode fee and three parts equal `feeOf` and `parts` of `Fee.lean` for every amount | `parts`, `feeOf` |
| `check_split_work` | not answered directly: bitwuzla gave no answer in 35 minutes, and a longer run was cut short by session restarts. The bound holds of the bytecode through `check_split_is_lean_parts` and the Lean theorem `work_bounds` | `work_bounds` |
| `check_cap_bounds` | passed, 3 paths | `capAt_le_ceiling` |
| `check_cap_monotone` | passed, 19 paths | `capAt_mono` |
| `check_cap_doubles` | passed, 16 paths | `capAt_eq` |
| `check_no_caller_changes_parameters` | passed, 27 paths: every state-changing function and an unknown selector, from any caller with any arguments | `caller_irrelevant` |
| `check_slash_two_accounted` | passed, 15 paths: two stakers, one slashed; every token a bond, credit, reserve or carry | `Reward.lean` |
| `check_slash_three_accounted` | passed, 20 paths: the same with three stakers | `Reward.lean` |
| `check_harvest_two_covered` | passed, 25 paths: after the survivor harvests, what it is still owed is within the reserve | `Covered` |
| `check_harvest_two_accounted` | passed, 27 paths | `Reward.lean` |
| `check_slash_two_covered` | timed out at 1,800 s (16 paths), unproven. The claim, pending within the reserve after a slash, is carried by `Reward.lean` (`Covered`, over unbounded naturals) and the fuzzed runs of `test_bond_reward.py` and `test_bond_invariant.py` | `Covered` |
| `check_slash_three_covered` | no answer after 40 minutes, stopped, unproven; carried as above. An earlier unsplit form, `check_a_slash_is_covered`, timed out at 3,000 s (37 paths) | `Covered` |

Three must-fail checks run during development (the cap is always its
start; the fee is never 12345; the work part uses fee / 4) each returned a
counterexample, so the solver
explores real inputs. Vyper dispatches through a jump table, so the last
check enumerates selectors concretely and leaves the arguments symbolic;
it needs `--storage-layout generic` because Vyper hashes mapping slots in a
different order from Solidity. CI regenerates the bytecode and fails on any
difference, then runs `tools/run_halmos.sh`: the ten checks that finish in
seconds on the default of the halmos solver (every row above marked passed, except
`check_split_team` and `check_split_creators`, which need bitwuzla), about
10 s in all, each required to pass. The bitwuzla checks and the two slash
coverage checks are run by hand.

The fuzzers echidna (2.2.7, 2.3.1) and medusa (1.3.1) do not run Vyper
0.4.3 contracts here: echidna crashes on any immutable and medusa fails to
compile Vyper. The invariant fuzzing is the stateful titanoboa suite until
they do; each new echidna and medusa release is retried against `src/`.

## Deep runs

`NOX_DEEP=N` raises every stateful suite to at least N random sequences
(`tests/conftest.py`, `runs`). Recorded locally at 5,000 sequences each:

| Suite | Sequences | Result | Time |
|---|---:|---|---|
| `test_bond_draw` | 5,000 | passed | 34 min |
| `test_bond_reward` | 5,000 | passed | 36 min |
| `test_token` | 5,000 | passed | 31 min |
| `test_ledger_invariant` | 5,000 | not completed locally: one process at 5,000 ran out of memory, and four seeded slices of 1,250 overran the time allowed | |

The market, bond, registry and differential machines take hours each at that
depth. `.github/workflows/nox-vyper-deep.yml` runs every suite nightly as
four seeded slices of 1,250 (5,000 in all), each under six hours; it has
not yet run on GitHub.

## What the tests show

| Test | Property | Lean theorem |
|---|---|---|
| `test_fee_split.py` | the split equals the spec on 7,000 fuzzed amounts over all of `uint256` and 12 boundaries | `split_sum`, `team_bounds`, `creators_bounds`, `work_bounds`, `split_exact` |
| `test_ledger.py` | cap schedule, exactly at the cap and one wei over, the second before and at a doubling, saturation at the ceiling, a ceiling below the start refused, exact settlement credits, pull payouts, exact pool shares, rolls, fee tokens refused | `capAt_eq`, `settle_pays`, `withdraw_own` |
| `test_no_privilege.py` | the check passes `src/` and refuses 13 privileged patterns and 500 fuzzed stored-address gates; allows per-object roles | `caller_irrelevant`, `team_no_power` |
| `test_orders.py` | pairing with the bond, signed listings and refused statements, a paid install settled with the exact split, escrow by confirmation and by window, stake freed after delisting | `settle_pays` |
| `test_channels.py` | cumulative vouchers settled with the fixed split, a replay skipped, forged, overdrawn and high-s signatures refused, top-ups, expiry, the rest refunded on close; a settle and a close in the block at expiry plus grace, in either order and either second, lose no wei | `settle_pays` |
| `test_differential.py` | 200 random sequences of 30 calls run on the Vyper contract and on the Solidity reference: the same calls revert, and held funds, every non-team credit, the creator pool and weights, listings, orders, channels and locked stake agree; vouchers signed for each contract are accepted by both, so their EIP-712 hashing matches. The fee split is not compared: the reference splits 10/20/70 by design, the product 30/20/50 | `split_sum` pins the split |
| `test_jury.py` | pairing; only the paired opener; five distinct jurors drawn and locked, exclusions kept; a 3-2 verdict and the two losers' forfeit; a redraw without quorum, then failure; appeals upheld (deposit to the majority) and reversed (deposit refunded); 60 fuzzed vote sets whose verdict equals `Jury.lean` | `majority_decides`, `no_quorum_no_verdict` |
| `test_disputes.py` | with the real NoxJury: a verdict for an unknown dispute refused; a contested delivery upheld (seller paid) or refunded (seller slashed); a lost score challenge slashes and delists, refunding the challenger; a bounty won by its earliest passing claim with the fixed split, claimants excluded from the panel; a lapsed bounty shared by the claimants; a failed jury voids a bounty and refunds the poster | `settle_pays`, `majority_decides` |
| `test_v4_header.py` | the three v4 attestation proofs (`tests/vectors/v4`, checked against the pinned keccak256 of v4) pass the header with their words; a short proof, every header field changed, a wrong word count and a word not below p are refused as nox_verify refuses them; 400 fuzzed header bytes are refused. Measured, calldata bytes excluded: 61,397 gas for the call that checks the header of a 115,024-byte proof, of which about 5,300 are the checks and the rest the call and the handling of Vyper of the proof argument (a call that only reads the length of the proof: 56,067). The proof is never copied into memory; passing it whole to an internal function cost 385,011 | |
| `test_v4_decode.py` | the three v4 attestation proofs decode to the layout `tests/v4_wire.py` gives, a line-by-line mirror of the Rust reader of v4; a proof cut short or extended by a byte, inflated counts and a field word not below p are refused; 40 fuzzed proofs (bytes changed, cut, appended) are refused exactly when the mirror refuses and otherwise decode to its layout. Measured, calldata bytes excluded: 1,763,695 gas for the header and decode of a 115,024-byte proof, most of it the check of each field word against p | |
| `test_v4_trees.py` | at the verifier draws of the positions v4 (`tests/vectors/v4/positions.json`), every opened value of the three attestation proofs is under its root; a changed position, a position too many or too few, and one byte changed in a fold group, a region, permutation or composition value, a periodic opening or any stream digest are refused; 150 fuzzed walks (depth 1 to 14, up to 32 leaves, repeated and out-of-tree indices, streams a digest short, exact or over) give the root `tests/v4_merkle.py`, a mirror of `expand`, gives, or are refused where it refuses. Measured, calldata bytes excluded: 3,960,868 gas for the openings of a 115,024-byte proof over its decoding, 5,728,046 with header and decode. About 1,000 gas per node: keccak256 over the 23-byte domain and two children about 275, the calldata read about 226, and the rest is loop and bounds checks | |
| `test_v4_transcript.py` | `tests/v4_transcript.py` reproduces, state for state, the transcript v4 logged for each attestation proof (`tests/vectors/v4/transcript.json`) and the positions its verifier draws; the Vyper transcript gives the mirror challenges, DEEP coefficients and positions on all three; every DEEP, fold and query nonce with a high bit changed, and a changed public word, are refused at a grind; 40 fuzzed bit flips in the roots, frame, periodic claims and final layer are refused exactly where the mirror refuses and otherwise give its challenges. Measured, calldata bytes excluded: 185,302 gas over decoding for a 115,024-byte proof | |
| `test_v4_fri.py` | the three attestation proofs fold to their final layers under the challenges v4 draws, as `tests/v4_fri.py`, a mirror of the fold check of v4, finds; each lane of each fold challenge changed and a changed position are refused; 40 fuzzed changes to a fold-group or final-layer value are refused exactly where the mirror refuses. Measured, calldata bytes excluded: 4,283,425 gas over the transcript for a 115,024-byte proof, most of it the 26 evaluations of the 256-coefficient final polynomial | |
| `test_v4_deep.py` | with the composition value v4 computes (`tests/vectors/v4/comp_z.json`), every query of the three attestation proofs is the DEEP combination, as `tests/v4_deep.py`, a term-by-term mirror of the check of v4 with inverses, finds; a composition value changed in either lane is refused; 40 fuzzed changes to a row, composition, periodic or layer-zero value are refused exactly where the mirror refuses. Measured, calldata bytes excluded: 2,468,253 gas over the transcript for a 115,024-byte proof | |
| `test_v4_compose.py` | with the image v4 pins (`tests/vectors/v4/attest-program.bin`), the composition at z of each attestation proof is the value v4 computes (`tests/vectors/v4/comp_z.json`); an image with any of four bytes changed is refused; under 40 fuzzed challenges the value equals that of `tests/v4_compose.py`, a mirror of the parse of v4, eval and `compose_ext`. Measured, calldata bytes excluded: 1,388,399 gas over the transcript; the image adds 3,780 calldata bytes | |
| `test_v4_verifier.py` | the two contracts end to end: the three proofs v4 pins verify under their words and the pinned image; 44 sampled bytes of each proof changed, a proof cut by 1 or 32 bytes or extended by 1, the words of another proof, each of the nine words changed, and a changed image are each refused; `RELEASES_FUNDS` is False; an openings address that is no contract, or a contract whose code is not `NoxV4Openings` (one answering True to every check), is refused at deployment, and the pinned hash equals that of `NoxV4Openings` as compiled. Measured: 14,302,344 gas for a 115,024-byte proof, calldata excluded; the proof and image add 118,804 calldata bytes (1.90M gas at 16 per byte, 4.75M at the EIP-7623 floor). Sizes: 19,732 and 10,644 bytes (`test_size.py`) | |
| `test_bond_reward.py` | 60 fuzzed runs of 40 steps (joins, top-ups, slashes, harvests, exits, withdrawals over five machines): the pending harvests never exceed what is set aside, and every token that entered is a bond, a credit, set aside or carried, to the wei; on a run found by search, the reference round-down rule harvests a wei more than it set aside and this rule does not | |
| `test_bond_tpm.py` | a quote signed by the attestation key passes; a changed challenge, release, key or signature is refused; the cases of the reference, every truncation and 150 fuzzed quotes are read exactly as the reference forge-built QuoteHarness reads them, or refused exactly where it refuses. P256VERIFY is supplied to the test EVM with EIP-7951 input and output rules (`tests/p256.py`) | |
| `test_bond_draw.py` | 40 fuzzed runs of 30 additions, removals and draws over slots across the whole tree (1 to 2^20) against a plain list: every prefix and the total are those of the list, every target finds the slot whose cumulative range holds it, a target not below the total is refused; slots 0 and 2^20 + 1 are refused | |
| `test_registry.py` | 40 fuzzed runs of 30 anchors, attestations, lock releases, challenges, verdicts, waits and withdrawals, side by side with the reference forge-built registry: both accept and refuse the same calls and agree on every credit, what is held, every machine bond and lock, and which releases are reproduced; the token balance is always held plus credit, to the wei. Scenarios: quorum after the window; a challenge holds the locks; refuted (attesters slashed, stake back, fee to the jurors); upheld (stake to the attesters' owners); a failed jury refunds, and a verdict is taken once | |
| `test_bond.py` | registration with a real quote, signed over the posture-bound qualifyingData, and each refusal (a quote binding another posture, and a posture with no IOMMU, one not enforcing or an unconfined grant, among them); genesis releases count for 180 days only, and a release outside them needs the registry; a quote binding a capsule set missing, extra or changed is refused (not enrolled, bond too small, a bad signature, a quote for another operator, a release not live, a second registration, a stale or current reference block); exit after 21 days with nothing locked; equivocation and contradiction slash the whole bond, half to the prover; only lockers lock and slash, only the jury forfeits, a lock needs a live release, an unlock after a slash does nothing; the cap | |
| `test_bond_invariant.py` | 40 fuzzed runs of 40 steps over every state change (top-ups, warming, exits, withdrawals, locks, equivocations, slashes, forfeits, harvests, credit withdrawals, time): after each step the token balance is bonds plus credits plus reserved plus carried, to the wei; pending harvests never exceed reserved; no lock exceeds its bond; active bond, bonded total and draw weight are each the sum of what they count | |
| `test_bond_blake3.py` | against the blake3 package (bindings of the Rust crate the kernel uses): every block edge from 0 to 1024 bytes, 200 fuzzed inputs, and the kernel 94-byte qualifyingData layout; and the v4 of NoxQuoteCheck fold and the kit release-set rule equal to the kernel, computed by `binding.rs` (through `userland/nsh_attest`) and `release_set.rs` (compiled unchanged) (`tests/vectors/binding.json`) | |
| `test_nox_deploy.py` | the four contracts as deployed, at addresses fixed in advance, each constructor checking its pairing: ten machines register with real quotes on a genesis release and warm; three attest a new release, accepted after the window, and a fourth re-attests onto it; another release, attested by three, is challenged, the real jury draws five machines from the weights of the bond (none an attester), they commit and reveal, and the refutation slashes the three through the registry, half to the challenger, the stake back; the tokens of the bond match what it owes; after 180 days the genesis machines are no longer active and the moved one is | |
| `test_nox_access.py` | what NOX unlocks, on the four contracts as deployed (`docs/roadmap/nox-access.md`), each path ending in tokens withdrawn: a bonded machine share of the slash of another; a paid install with the fee split and an escrowed purchase confirmed; a bounty claimed by two machines, judged by the real jury and paid, its jurors paid | |
| `test_anvil_quote.py` | run only with `NOX_ANVIL_RPC` set to a local anvil (run for each release, [`docs/release-check.md`](docs/release-check.md)): the compiled NoxQuoteCheck deployed there and checked on the P256VERIFY of the node. With `--hardfork osaka` (EIP-7951) a quote signed by the attestation key passes and the same quote with its signature, challenge, release or posture changed is refused; with `--hardfork prague`, which has no P256VERIFY, the signed quote is refused, so a chain without the precompile admits no machine | |
| `test_gas_table.py` | the gas of all 35 calls users, operators, jurors and challengers send, in one scenario on the set deployed together, each measured as its own transaction (earlier writes committed, warm sets emptied, the refund capped as EIP-3529 caps it), equal to the table in `docs/gas.md`; any change that moves a figure fails until the table is regenerated with `NOX_WRITE_GAS=1` | |
| `test_fork_market.py` | run only with `NOX_FORK_RPC` set (run for each release, [`docs/release-check.md`](docs/release-check.md)) (and `NOX_FORK_BLOCK`, a block the RPC still serves): on a fork of Ethereum mainnet, the seven contracts deployed on live $NOX as `tools/deploy_plan.py` plans them and its 23 self-checks passed; a buyer paid real $NOX from a holder; a machine registered and warmed, a paid listing bought, the payment arriving whole and the seller paid the price less the fee. With `NOX_FINAL_BIN`, the fork is first upgraded to the token final implementation and the run repeats. The P-256 check runs on the EIP-7951 stand-in, since the Python EVM has no P256VERIFY | |
| `test_final_pin.py` | run only with `NOX_FORK_RPC` set (run for each release, [`docs/release-check.md`](docs/release-check.md)): `deploy_plan.final_ok` on a fork of mainnet refuses the current implementation and a contract that only returns the version string of the final, refuses the code of the final at an address that is not its own `__self`, accepts the final as batch 2 installs it (with `NOX_FINAL_BIN`), and refuses it once the EIP-1967 admin slot is set | |
| `test_deploy_privilege.py` | `formal/Formal/Nox/Deploy.lean` tables held to the compiled code: each contract state-changing ABI exactly, every edge joining real functions, every paired function refusing an ordinary account with its own reason on the deployed set | |
| `test_reentrancy_check.py` | the reentrancy check passes `src/` and finds unguarded external calls directly, through an internal function and through a module | |
| `test_differential_jury.py` | 80 fuzzed cases of a contested delivery, a score challenge or a bounty, judged by NoxJury and by the reference pair on the same votes by seat and the same reveals: the verdict, the credit of every party, the order, listing and bounty states, the bond of the losing machine and held funds agree. Covered: contests upheld, refunded with a slash and refunded after a failed jury; score challenges lost, upheld and failed; bounties won, unmet and void. Jurors differ (each seed binds the address of its jury) and are not compared | `majority_decides` |
| `test_ledger_invariant.py` | 300 random sequences of 40 calls: balance equals credit plus held plus pooled, held under the cap, team credit falls only on its own withdrawal | `reachable_solvent`, `reachable_held_le_cap`, `team_only_receives` |
