# Verification: source checkers and test suites

This page covers the two source checkers and the titanoboa test suites,
stateful fuzzing included.

## Source checkers

```sh
python3 -I tools/check_no_privilege.py src/*.vy
python3 -I tools/check_reentrancy.py src/*.vy
```

Each parses every file with the parser of the pinned compiler and exits 1 on a
finding; on the current sources each prints `67 files, 0 findings`.

`check_no_privilege.py` refuses `selfdestruct`, a code-deploying builtin,
`tx.origin`, a `raw_call` other than a literal static call or a bounded
payout (literal `revert_on_failure=False`, gas at most 100,000 given as a
literal or constant, no delegate flag), a comparison of `msg.sender` with
a contract-wide value, and an external function or contract-wide variable
with a governance name (owner, admin, guardian, timelock, pause, upgrade,
`set_` and others). It admits two narrow forms: `create_minimal_proxy_to`
of an immutable marked `# paired:` with a salt and no value (the chunk
escrow deposit addresses), and an external function named only as a
setter, marked `# own record:` on its `def` line, that compares
`msg.sender` with the role of one object (the proof bounty `setSealKey`).
`check_reentrancy.py` refuses an external function
without `@nonreentrant` that reaches an `extcall`, a `send` or a non-static
`raw_call`, directly, through an internal function or through a module.
`tests/test_no_privilege.py` and `tests/test_reentrancy_check.py` show
each checker refusing the patterns it names.
`tools/audit_scope.py --check` holds the scope table and the freeze of
`audit-scope.md` to the sources (`tests/test_audit_scope.py`).

## Test suites

```sh
pip install --require-hashes -r compiler.lock
pip install -r tests/requirements.txt
tools/run_tests.sh pytest.log
```

`run_tests.sh` runs each test file in its own process and appends every
report to the log. The differential suites need the Solidity reference
built first (`cd nox/package/contracts && python3 -I tools/fetch_deps.py
&& forge build --no-lint`); without it they skip, and with
`NOX_REQUIRE_REFERENCE=1` they fail instead.

| Area | Files | What they show |
|---|---|---|
| fee and ledger | `test_fee_split.py`, `test_ledger.py`, `test_ledger_invariant.py` | the split equals `Fee.lean` on fuzzed amounts over all of `uint256` and on boundaries; the cap schedule; exact pool shares; fee tokens refused; under random sequences, balance equals credit plus held plus pooled, held stays under the cap, and the credit of the team falls only on its own withdrawal |
| listings, orders, channels | `test_orders.py`, `test_channels.py` | signed listings and refused statements, paid and escrowed purchases with the exact split, stake freed after delisting; cumulative vouchers, a replay skipped, forged and high-s signatures refused, a settle and a close at expiry plus grace losing no wei |
| disputes and juries | `test_disputes.py`, `test_jury.py` | contested deliveries, score challenges and bounties judged by the real jury; the draw, commit and reveal, a verdict equal to `Jury.lean` on fuzzed votes, forfeits, redraws and appeals |
| machine bond | `test_bond.py`, `test_bond_invariant.py`, `test_bond_reward.py`, `test_bond_draw.py` | every registration refusal, genesis expiry, exit, slashes and forfeits; under fuzzed runs, every token in the bond is a bond, credit, reserve or carry to the wei, pending harvests stay within the reserve, and the draw tree matches a plain list |
| quote check | `test_bond_tpm.py`, `test_bond_blake3.py`, `test_bond_calls.py` | quotes read and refused exactly as the reference parser does; BLAKE3 equal to the Rust crate and the binding of the kernel; the call encoders of the OS equal to the compiled ABI |
| registry | `test_registry.py` | fuzzed runs side by side with the reference registry: the same calls accepted and refused, the same credits, locks and reproduced releases |
| chunk escrow | `test_escrow.py`, `test_escrow_invariant.py` | every function and revert of `NoxChunkEscrow` and `NoxDepositForwarder` on chunks, trees, keys and deposit addresses derived as `userland/nonos_nox_chunks` derives them; under random sequences the results of `Escrow*.lean` and `Forwarder.lean`: held exactly the open orders, balance exactly credit plus held plus pooled, a refund whole, a closed order unchanged, no deposit address moved by the call of another order, `fundFrom` exact |
| proof bounty | `test_bounty.py`, `test_bounty_invariant.py`, `test_differential_bounty.py` | every function, revert and verdict branch of `NoxProofBounty`, the OS `seal(bytes32,bytes32,bytes[5])` through the fallback; under random sequences the results of `Bounty*.lean` (P8, P14, P15, the cover, `payout_whole`, `closes_once`, P22 and P24) and every claim lock released; against the Solidity reference on fuzzed bounties, every observable agrees |
| the set together | `test_nox_deploy.py`, `test_nox_access.py`, `test_market_invariant.py`, `test_gas_table.py` | the contracts deployed with their pairings: registration, attestation, challenge and slash; paid, escrowed and bounty paths ending in withdrawals; under random sequences no token is created or lost; the gas table in `gas.md` |
| draw seed | `test_block_mix.py`, `test_jury_draw_grind.py`, `test_tpm_audit_world.py`, `test_jury_calls.py`, `test_jury_step.py` | the mix read from field 13 equals an independent RLP decoder on headers from London to past Prague; a header not whole, not post-merge or not hashing to the block is refused; a proof only up to 128 blocks and the hash only after; on anvil from Cancun to Osaka and on mainnet headers through a fork, the header a node gives proves the mix it reports; a ground draw or audit seed block moves no seat and no audit; the jury calls and the seed plan of the OS (`nonos_nox_work`) are what the contracts take in the block each call lands in; at each point of a panel, from its draw to its finalize, reopen or failure, the step the OS names is one the jury takes, and a wait is one where it takes none |
| TPM audit | `test_tpm_audit.py` | once per epoch, in its window, anyone opens a free challenge on the drawn machine and takes half the bond of a fake; outside the window, twice, or with no draw weight it is refused |
| TPM challenge | `test_tpm_challenge.py` | a not-genuine verdict slashes the machine for the challenger; a genuine one clears it; the winners share the fee and the remainder burns; a failed jury burns the fee; one open challenge per machine, none without bond or jury; only the jury delivers; the bond registers with no list and only its named challenge slashes |
| deployment and privilege | `test_deploy_plan.py`, `test_deploy_privilege.py`, `test_no_privilege.py`, `test_reentrancy_check.py`, `test_size.py` | the plan deploys and self-checks; `Deploy.lean` tables equal the compiled ABI of all thirteen contracts, every paired function refuses an ordinary account, and each paired gate refuses every contract of the set the tables leave out; the checkers; every contract under EIP-170 |
| listing registry and proof anchor | `test_listing_registry.py`, `test_listing_invariant.py`, `test_proof_anchor.py`, `test_os_abi.py` | every function and revert of `NoxListingRegistry` and `NoxProofAnchor`; the listing id as marketplace_abi derives it; the Published and Withdrawn logs parsed byte for byte as `settle_proto/src/registry_log.rs` parses them, URIs of 1 to 256 bytes; `releaseOf` and `anchoredAt` answers in the word counts the landed check of the wallet reads; the publish and withdraw rules against `NoxMachineBond` with a registered machine that then requests exit; under random sequences by four machines, a stranger and machines turning inactive, every call accepted exactly when a Python model accepts it, every row equal to those of the model, a row bound to its first machine for good, a withdrawn row unchanged, and the rows `registry_current.rs` would build from the logs equal to the live rows of the model; the first anchoring of a triple kept; the OS kinds 6 to 8 and views 40, 41 and 50 against the compiled ABI |
| differential | `test_differential.py`, `test_differential_jury.py`, `test_differential_bounty.py` | the settlement, jury and proof bounty against the Solidity reference in `nox/package/contracts` on fuzzed sequences; every observable agrees except the fee split of the settlement, which differs by design |
| STARK verifier | `test_v4_header.py`, `test_v4_decode.py`, `test_v4_trees.py`, `test_v4_transcript.py`, `test_v4_fri.py`, `test_v4_deep.py`, `test_v4_compose.py`, `test_v4_verifier.py` | each stage against a line-by-line Python mirror of the Rust v4 verifier on the three pinned attestation proofs and fuzzed changes; the two contracts end to end, every sampled byte change refused |
| shielded pool | `test_shield_pool.py`, `test_shield_record.py`, `test_shield_conservation.py`, `test_shield_trust.py`, `test_shield_plan.py`, `test_shield_notes.py`, `test_shield_change.py`, `test_shield_gas.py` | every refusal and the root window; the record against pinned vectors; per asset, holdings equal unspent notes plus credits under random sequences; no role or restricted entry; the deployment plan |
| node-gated | `test_anvil_quote.py`, `test_fork_market.py`, `test_final_pin.py`, `test_fork_burn.py`, `test_fork_wallet_publish.py`, `test_devnet_flows.py`, `test_deploy_rehearsal.py`, `test_shield_fork.py` | see `release-check.md`; `test_devnet_flows.py` runs the ten flows of `devnet-flows.md` on a devnet it starts, with a swtpm as the TPM (`test_devnet_tpm.py` holds the juror check alone and needs only swtpm and tpm2-tools); `test_shield_fork.py` runs when `anvil` is on `PATH` or named by `NOX_ANVIL`, or on the running local node `NOX_SHIELD_NODE` names |

### Stateful fuzzing

The invariant suites use Hypothesis stateful machines on titanoboa:
`test_ledger_invariant.py`, `test_bond_invariant.py`,
`test_bond_reward.py`, `test_bond_draw.py`, `test_market_invariant.py`,
`test_registry.py`, `test_differential.py`, `test_escrow_invariant.py`,
`test_bounty_invariant.py`, `test_listing_invariant.py`,
`test_shield_conservation.py`. `NOX_DEEP=N` raises each of the first ten to at least N sequences
(`tests/conftest.py`, `runs`); `SHIELD_EXAMPLES=N` sets the last. A failure
replays with the same `NOX_DEEP` and `--hypothesis-seed`. The nightly
depth of the seven deep suites also runs as a grid of small chunks
(`nox/vyper/tools/fuzz_grid.py`); its results and log hashes are in
`nox/vyper/docs/fuzz-results.md`. echidna and medusa are not used.
