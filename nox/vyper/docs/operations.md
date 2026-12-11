# Operations

This page covers deployment, the local devnet and the release check. The
repository sends no transaction to a public network: the deploy tools
print unsigned transactions, and the deployer sends them. `tools/devnet.py`
sends only to a local anvil node at 127.0.0.1.

The Vyper set in `nox/vyper/src` is the only deployable set, and
`tools/deploy_plan.py` (with `tools/shield_plan.py` for the shielded
pool) is the only deploy path. The Solidity contracts in
`nox/package/contracts` are a test reference for the differential fuzz in
`tests/`, are never deployed, and have no deploy script; their timelock
and guardian roles exist only in that reference.
`nonos-ci/check-deploy-set.sh` fails if a deploy script names that
reference.

## Deploying the set

`tools/deploy_plan.py` plans the twelve contracts of the set on an
existing token. It is run as `deploy_plan.py CONFIG.json > PLAN.json`, or
from Python as `deploy_plan.plan(config)`. Planning reads the token, so it
runs on a fork of the target chain (`boa.fork(RPC)`), as
`tests/test_fork_market.py` does.

| Configuration key | Meaning |
|---|---|
| `deployer`, `nonce` | the sending address and its next nonce |
| `token` | the token the set holds |
| `treasury` | receives slash shares with no active bond, and registry remainders |
| `team` | receives the team 30% of each fee |
| `enrol_roots` | one to four TPM enrolment roots |
| `genesis_images` | up to four images, each with `pcr_select_hash`, `pcr_digest` and `capsule_measurements` |
| `min_bond`, `bond_cap_start`, `bond_cap_ceiling` | the bond minimum and cap |
| `cap_start`, `cap_ceiling`, `jury_fee` | the settlement cap and jury fee |
| `registry_jury_fee`, `registry_stake` | the registry jury fee and challenge stake |
| `bounty_jury_fee` | the jury fee of the proof bounty |
| `escrow_cap_start`, `escrow_cap_ceiling` | the cap of the chunk escrow on held orders |
| `token_final_required` | optional, default true; false waives the final-implementation checks below |

`plan` does the following, and raises on the first failure:

1. Compiles every contract with the pinned Vyper and refuses if
   `NoxV4Openings`, `NoxQuoteCheck` or `NoxDepositForwarder` does not
   hash to the code hash pinned in `NoxV4Verifier.vy`, `bond_state.vy` or
   `NoxChunkEscrow.vy`.
2. Computes each genesis release id: keccak256 of the release tag, the
   image id (keccak256 of the image tag, the SHA-256 of the PCR selection
   and the PCR digest) and the release set (BLAKE3 over
   `"nonos.attest.release-set.v1"`, the count and the distinct capsule
   measurements in ascending order). Anyone can recompute it from the
   published image.
3. Predicts every address from the nonces of the deployer and builds the twelve
   creation transactions in order: openings, verifier, quote check, bond,
   settlement, jury, registry, proof bounty, deposit forwarder, chunk
   escrow, listing registry, proof anchor. The bond names the proof bounty
   as its client and the jury names the registry and the proof bounty,
   each by predicted address; the forwarder names those of the escrow; the
   listing registry names those of the bond. The three after the registry leave
   the first seven nonces as they were, and the listing registry and
   proof anchor leave those of the first ten. Neither takes a configuration key.
4. Where the token has code, checks it (below).
5. Sends the twelve transactions in a local EVM from the same deployer and
   nonces, the pairing check of every constructor included, and runs the
   self-check on the result.

### Token checks

For mainnet $NOX, unless `token_final_required` is false, `final_ok`
reads the chain and refuses with what it observed when:

- the code at the EIP-1967 implementation slot of the proxy does not have the
  length and masked keccak256 pinned in `tools/final_token_pin.json`, or
  either of its two `__self` immutables is not the address of the implementation;
- the EIP-1967 admin slot is not zero;
- `upgradeToAndCall` sent from the Safe succeeds;
- `noxVersion()` is not `"NONOS_NOX_FINAL"`.

The version string is read last, so no answer from other code is trusted.
For every token, `token_ok` then requires 18 decimals and a supply below
2^61 * 10^9 base units.

### After sending

The deployer sends the twelve transactions as planned, from that address
and those nonces, and runs `deploy_plan.self_check(PLAN)` read-only on a
fork of the chain. It confirms that each address holds the planned runtime
code followed only by immutable data, repeats the token checks, and reads
back 42 pairings and parameters (`grep -c '^        ("'
tools/deploy_plan.py`), among them the verifier `RELEASES_FUNDS` False,
the registry and the proof bounty as the clients of the bond, the two clients of the jury, the escrow and forwarder naming each other, the escrow deposit
initcode hash, and the escrow `MAX_DELIVERY` and `DISPUTE_WINDOW` equal
to those of the OS, the bond of the listing registry, that the registry is no client
of the bond, its `MAX_URI` equal to the OS `MAX_URL` (256), its EIP-712
domain name "NONOS Listing", version 1, chain and address, and the proof
anchor `RELEASE_PROOF` equal to the OS kind 1. The OS
`forwarder_initcode_hash` for the chain
(`userland/nonos_nox_config/src/escrow.rs`) is pinned to the escrow
`FORWARDER_INITCODE_HASH()`, generated into
`userland/nonos_nox_config/src/escrow_pins.rs` by `tools/escrow_pins.py`
from the compiled set deployed with the deployment inputs of the chain.
Today only the devnet has an entry; a chain without one refuses every
escrow order. A nonce spent elsewhere first, or
other code at a planned address, fails it (`tests/test_deploy_plan.py`).

## Deploying the shielded pool

`tools/shield_plan.py CONFIG.json > PLAN.json` plans `NoxShieldPool`
alone. The configuration gives `chain_id`, `deployer`, `nonce`,
`verifier`, `verifier_code` (the verifier full runtime code) and
`token`. The tool checks the addresses and code are well formed, builds
the creation transaction with the code hash of the verifier as a constructor
argument, predicts the address of the pool, and dry-runs the constructor on a
local EVM with the code of the verifier placed at its address.
`shield_plan.self_check(plan, code)` checks deployed code against the
plan: the planned runtime followed by exactly two immutable words, the
verifier and the token (`tests/test_shield_plan.py`).

## The local devnet

`tools/devnet.py` brings up the devnet the OS development builds use
(chain 31337, `userland/nonos_nox_config/src/deploy/devnet.rs`) and
re-records the userland fixtures read on it. From the repository root,
on a fresh anvil fork of mainnet:

```sh
anvil --port 8761 --chain-id 31337 --hardfork osaka \
    --fork-url https://mainnet.gateway.tenderly.co --fork-block-number 26578595
python3 -I nox/vyper/tools/devnet.py http://127.0.0.1:8761
```

The tool refuses a node with another chain id or fork block, or one that
has mined past the fork block. It sets the first anvil account to nonce
0 and sends the twelve planned transactions from it, runs `self_check`
against the node, registers and warms one machine on a quote from a fixed
P-256 key, lists a 25 NOX paid install and buys it, and sends the meter
channel calls. NOX comes from the listed Uniswap V2 pair, impersonated on
the node only. It then writes `devnet_buy.json` (nonos_nox_receipt),
`devnet_work_reads.txt` (market_proofs) and `meter_devnet.txt`
(nonos_nox_meter), and prints each address and block for `devnet.rs`.
`--out DIR` writes the fixtures under DIR instead. Every key, timestamp
and fee is fixed, so two runs on fresh nodes write the same bytes. After
a change to the set, rerun it, copy the printed addresses and blocks
into `devnet.rs` and its test and the order and listing ids of the buy
into `userland/settle_proto/tests/purchased.rs`, then run the tests of
market_proofs, nonos_nox_receipt, nonos_nox_meter, settle_proto and
nonos_nox_config (with `--features devnet`).

`tools/escrow_pins.py` deploys the same set from the same inputs
(`devnet.config()`, the first anvil account at nonce 0) in a local
titanoboa EVM, with the test token at the $NOX address, and writes the
escrow `FORWARDER_INITCODE_HASH()` into
`userland/nonos_nox_config/src/escrow_pins.rs`; `--check` compares
instead and exits 1 on any difference. `tests/test_escrow_pins.py` runs
that comparison, then funds through `fundFrom` the devnet order of
`userland/nonos_nox_meter/tests/fixtures/escrow_order_devnet.txt` at the
deposit address the OS derived for it.

## Release check

`tools/run_tests.sh` runs every test file in its own process. The suites
that need a node skip without one; a release requires each to have run,
with the result recorded in `release-check.md`.

## Continuous integration

`.github/workflows/nox-vyper.yml` installs the compiler from
`compiler.lock`, builds the Solidity reference for the differential
tests (`forge build --no-lint`), checks the bytecode of the symbolic
suite (`tools/gen_bytecode.py --check`) and the OS forwarder initcode
hashes (`tools/escrow_pins.py --check`), runs
`tools/run_halmos.sh`, both checkers and `tools/run_tests.sh` with
`NOX_REQUIRE_REFERENCE=1`, and fails on any skip other than the node-gated
suites. `.github/workflows/nox-vyper-deep.yml` runs the stateful suites
nightly as four seeded slices each, with `NOX_DEEP=1250`.
