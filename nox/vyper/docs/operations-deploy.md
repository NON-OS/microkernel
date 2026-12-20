# Operations: deploying the set and the shielded pool

This page covers the deploy plan, the token checks, what to do after
sending, and the deploy of the shielded pool.

## Deploying the set

`nox/vyper/tools/deploy_plan.py` plans the thirteen contracts of the set on an
existing token. It is run as `deploy_plan.py CONFIG.json > PLAN.json`, or
from Python as `deploy_plan.plan(config)`. Planning reads the token, so it
runs on a fork of the target chain (`boa.fork(RPC)`), as
`tests/test_fork_market.py` does.

| Configuration key | Meaning |
|---|---|
| `deployer`, `nonce` | the sending address and its next nonce |
| `token` | the token the set holds |
| `team` | receives the team 30% of each fee |
| `tpm_jury_fee` | the fee a challenger pays to have a jury check that a machine runs in a genuine TPM (`NoxTpmChallenge`) |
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
3. Predicts every address from the nonces of the deployer and builds
   the thirteen creation transactions in order: openings, verifier,
   quote check, bond, settlement, jury, registry, proof bounty, deposit
   forwarder, chunk escrow, listing registry, proof anchor, TPM
   challenge. The bond names the proof bounty as its client and the TPM
   challenge as its `tpmChallenge`, and the jury names the registry, the
   proof bounty and the TPM challenge, each by predicted address; the
   forwarder names that of the escrow; the listing registry names that
   of the bond; the TPM challenge names the bond and the jury. Each
   later contract leaves the nonces before it as they were. The listing
   registry and the proof anchor take no configuration key.
4. Where the token has code, checks it (below).
5. Sends the thirteen transactions in a local EVM from the same deployer and
   nonces, the pairing check of every constructor included, and runs the
   self-check on the result.

### Token checks

For mainnet $NOX, unless `token_final_required` is false, `final_ok`
reads the chain and refuses with what it observed when:

- the code at the EIP-1967 implementation slot of the proxy does not have the
  length and masked keccak256 pinned in `nox/vyper/tools/final_token_pin.json`, or
  either of its two `__self` immutables is not the address of the implementation;
- the EIP-1967 admin slot is not zero;
- `upgradeToAndCall` sent from the Safe succeeds;
- `noxVersion()` is not `"NONOS_NOX_FINAL"`.

The version string is read last, so no answer from other code is trusted.
For every token, `token_ok` then requires 18 decimals and a supply below
2^61 * 10^9 base units.

### After sending

The deployer sends the thirteen transactions as planned, from that address
and those nonces, and runs `deploy_plan.self_check(PLAN)` read-only on a
fork of the chain. It confirms that each address holds the planned runtime
code followed only by immutable data, repeats the token checks, and reads
back 45 pairings and parameters (`grep -c '^        ("'
tools/deploy_plan.py`), among them the verifier `RELEASES_FUNDS` False,
the registry and the proof bounty as the clients of the bond, the three clients of the jury and its fourth slot empty, the bond naming the TPM challenge without making it a client, the escrow and forwarder naming each other, the escrow deposit
initcode hash, and the escrow `MAX_DELIVERY` and `DISPUTE_WINDOW` equal
to those of the OS, the bond of the listing registry, that the registry is no client
of the bond, its `MAX_URI` equal to the OS `MAX_URL` (256), its EIP-712
domain name "NONOS Listing", version 1, chain and address, and the proof
anchor `RELEASE_PROOF` equal to the OS kind 1. The OS
`forwarder_initcode_hash` for the chain
(`userland/nonos_nox_config/src/escrow.rs`) is pinned to the escrow
`FORWARDER_INITCODE_HASH()`, generated into
`userland/nonos_nox_config/src/escrow_pins.rs` by `nox/vyper/tools/escrow_pins.py`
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
