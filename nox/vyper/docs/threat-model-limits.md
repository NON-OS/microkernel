# Threat model: known limits

This page covers the known limits of the contracts and what the model leaves
out.

## Known limits

- The STARK verifier proves 78 bits, below the 100 required of anything
  that moves funds (`grep -n BITS src/NoxV4Verifier.vy`); `RELEASES_FUNDS`
  is False and no contract calls it.
- The jury seed is the RANDAO mix of the draw block, proved by its
  header, which the builder of the block cannot choose (review J10,
  fixed; the audit seed likewise, T1). If no one draws with a proof for
  128 blocks the hash of the draw block seeds it instead, and a party
  that built that block and kept every proof out that long seats its
  own machines. `tests/test_jury_draw_grind.py`.
- A party holding most of the machines with draw weight decides juries.
  The per-machine draw cap (review J2) makes weight follow machines rather
  than bond; a party that splits its bond across machines with no genuine
  TPM gets around that cap until each is challenged and slashed, so the
  cap on total bond and the bond such a party risks bound how fast it gets
  there; the code cannot rule it out.
- `solvent()` holds for a plain fixed-supply token; a token whose balances
  moved without a transfer could break it, and then the bond takes no new
  bond.
- The registry root in the posture of a machine is recorded in an event and not
  checked on chain; it differs between machines on one release.
- The shielded pool takes token deposits with a plain `transferFrom` and
  does not measure the balance change; it relies on $NOX moving the exact
  amount between an account and a contract. Its proof verifier is not
  part of this set; the pool accepts the code hash given at construction.
- `NoxWorkSettlement` is 755 bytes under the EIP-170 limit, the proof
  bounty 10,724 and the chunk escrow 10,838 (`python3 -m pytest -q -s -p
  no:cacheprovider tests/test_size.py`).
- The chunk escrow does not slash the bond of the payee on a proven bad chunk:
  `Escrow.lean` leaves the slash to the bond, and nothing in the terms
  binds `bondId` to the payee who delivers, so a slash there would let a
  buyer name any machine. `bondId` is carried in the terms and the order
  id and checked by no call.
- A proven bad chunk moves the order to disputed; the whole amount is
  credited when the refund is sent with the opening of `refundCommit`,
  since the dispute call carries no refund address. Until then it stays
  held.
- The deposit addresses of the escrow use Vyper `create_minimal_proxy_to`
  initcode, whose 9-byte loader differs from the 10-byte one of
  `nonos_nox_chunks::clone_initcode_hash`; the deployed clone code is
  EIP-1167 either way. The hash the OS pins must be the escrow
  `FORWARDER_INITCODE_HASH()`, or NOX sent to the address it derives
  reaches no clone the escrow can deploy.
- Tokens other than NOX, and ETH, sent to a deposit address stay there.
- The pools of the escrow are weighted to the payee of each release, so a payee
  alone in an epoch claims back the 70% of the fee that goes to the pools.
- The proof bounty has no cap on what it holds.
- An operator key is the operator to keep: a stolen key can sign
  statements that slash the bond of its machine.
- The listing registry cannot check the publisher Ed25519 or ML-DSA-65
  release signature (the EVM has no precompile for either). Any active
  the operator of the machine can publish a row naming any publisher key, so the
  first publish of a `(listingId, releaseId)` pair can be taken by a
  machine that is not that of the publisher, which then blocks the publisher
  from that pair. Readers accept a row only when its `releaseHash` matches
  a document that publisher signed and its `bondId` is the machine that
  `NoxWorkSettlement.listingOf` records for the work listing the
  publisher-signed commerce block names (a Work mode sale names its work
  listing id, which commits to that machine). A commerce block in another
  settle mode names no machine, so for such an entry a row published first
  by another machine cannot be told apart and blocks the publisher from
  that pair.
- The registry takes `bondId` to be a `NoxMachineBond` machine id. On the
  work market the wallet sends the machine typed on its publish screen,
  once `machineOf` shows it active and operated by the sending account
  (`capsule_wallet_nonos/src/wallet/intent/machine.rs`). The wallet does
  not check that machine against the work listing of the commerce block;
  a row naming another machine is published and readers drop it under the
  rule above. A call that sends the `BOND_TAG` bond id of the Listing
  market (`marketplace_abi/src/ids/derive.rs`) is refused (`"not
  operator"`) unless that word happens to be a machine id whose operator
  sends it.
- A machine that is not active (exiting, exited or slashed, or whose
  release no longer counts) can neither update nor withdraw its rows; they
  stay published. Readers drop rows of an inactive bond themselves, with
  `NoxMachineBond.isActive`.
- `settle_proto/src/registry_current.rs` reads the Published and Withdrawn
  logs and does not filter by bond; it shows the latest publish of a pair
  that no Withdrawn names. Since the registry refuses a publish of a pair
  bound to another machine and any publish after a withdrawal, the logs
  never show a pair rewritten by a second machine or republished after
  its withdrawal.
- An anchor proves only that the hash existed by its block. Anyone may
  anchor any hash under any scope, including a listing id that is not
  theirs; `Anchored` names the sender.
- No relayer exists. Every call is sent by the account it concerns.

## Out of scope

The kernel, the TPM vendors and firmware, the Rust prover and verifier,
the Ethereum client and consensus, the wallet and front ends.
