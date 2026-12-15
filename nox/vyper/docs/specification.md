# Specification

This page states what each contract in `nox/vyper/src` does: its purpose,
state, external functions, events, revert reasons and constants. The code
is the authority; the Lean modules in `formal/Formal/Nox` state the fee,
cap, ledger, reward and jury rules the code implements. Every contract is
compiled with Vyper 0.4.3, pinned by wheel hash in `compiler.lock`.

## Rules common to every contract

- No owner, admin, guardian, pause, proxy, setter, `selfdestruct` or
  delegate call. Every parameter is a constant or a constructor immutable,
  and no function changes a pairing after construction. One exception to
  the proxy rule: each deposit address of `NoxChunkEscrow` is an EIP-1167
  clone that delegates to `NoxDepositForwarder`, whose code the escrow
  checks byte for byte at construction and whose address is an immutable;
  no call changes what a clone runs (`nox/vyper/tools/check_no_privilege.py` admits
  `create_minimal_proxy_to` only of a paired immutable, with a salt and no
  value).
- Payouts are pulled. A contract credits an address, and only that address
  withdraws its credit, to any recipient it names.
- Every external function that reaches an external call other than a
  static call is `@nonreentrant`.
- Token movements go through `nox/vyper/src/nox_flow.vy`. The forwarder `allow`
  approves the escrow and moves nothing; the escrow then pulls through
  `nox_flow.vy`. `pull` and `send` refuse a
  zero amount (`"zero amount"`), a call returning false (`"transfer
  failed"`) and any transfer whose balance change differs from the amount
  (`"fee charged"`). A token returning no value is accepted.
- Every failure is an `assert` with a reason string, listed per contract
  on the pages below.

The constants in the tables of those pages are those of the source files; `grep
-nE "^[A-Z_0-9]+: (public\()?constant" src/*.vy` lists every one.

## The set

`nox/vyper/tools/deploy_plan.py` deploys thirteen contracts in this order, each
constructor checking its pairing with the others. `NoxShieldPool` is
deployed on its own by `nox/vyper/tools/shield_plan.py`.

| # | Contract | Holds | Constructor checks |
|---|---|---|---|
| 1 | `NoxV4Openings` | nothing | none |
| 2 | `NoxV4Verifier` | nothing | the code hash of the openings contract equals `OPENINGS_CODEHASH` |
| 3 | `NoxQuoteCheck` | nothing | none |
| 4 | `NoxMachineBond` | machine bonds, slash shares, credit | the code hash of the quote check equals `QUOTE_CHECK_CODEHASH`; nonzero addresses; `0 < cap_start <= cap_ceiling`; the TPM challenge it names, predicted |
| 5 | `NoxWorkSettlement` | held payments, fee pools, credit | the bond names this contract as its settlement and the given jury as its jury |
| 6 | `NoxJury` | appeal deposits, credit | the bond names this contract as its jury and the given settlement; each client is a client of the bond or the TPM challenge the bond names |
| 7 | `NoxReleaseRegistry` | challenge fees and stakes, credit | the bond names this contract as a client |
| 8 | `NoxProofBounty` | rewards and jury fees, credit | the bond names this contract as a client and the given jury as its jury; the jury names this contract among its clients |
| 9 | `NoxDepositForwarder` | nothing | nonzero escrow |
| 10 | `NoxChunkEscrow` | held orders, fee pools, credit | the runtime code hashes of the forwarder to `FORWARDER_CODEHASH`, is `FORWARDER_RUNTIME` bytes plus one immutable word, and names this contract; nonzero team; `0 < cap_start <= cap_ceiling` |
| 11 | `NoxListingRegistry` | nothing | nonzero bond |
| 12 | `NoxProofAnchor` | nothing | none |
| 13 | `NoxTpmChallenge` | challenge fees, credit | the bond names this contract as its TPM challenge |

The bond is deployed before the settlement, jury, registry and proof
bounty, so its constructor takes their addresses as predicted from the
the nonces of the deployer; the client list of the bond is the proof bounty, the
registry being its first client by construction. The jury names the
registry, the proof bounty and the TPM challenge as its clients. The forwarder takes the
the predicted address of escrow. The three contracts after the first seven
leave the seven nonces and addresses as they were, and the listing
registry and proof anchor leave those of the ten, and the TPM challenge,
deployed last, leaves those of the twelve. The chunk
escrow, the listing registry and the proof anchor are clients of neither
the bond nor the jury; the registry only reads the bond `isActive` and
`operatorOf`.
`formal/Formal/Nox/Deploy.lean` lists every state-changing function with
who may call it and every call between contracts;
`tests/test_deploy_privilege.py` holds that table to the compiled ABI.

## Pages

| Page | Contracts |
|---|---|
| [`specification-verifier.md`](specification-verifier.md) | `NoxV4Openings`, `NoxV4Verifier` and `NoxQuoteCheck` |
| [`specification-bond.md`](specification-bond.md) | `NoxMachineBond` |
| [`specification-settlement.md`](specification-settlement.md) | `NoxWorkSettlement` |
| [`specification-jury.md`](specification-jury.md) | `NoxJury` |
| [`specification-releases.md`](specification-releases.md) | `NoxReleaseRegistry`, `NoxListingRegistry` and `NoxProofAnchor` |
| [`specification-proof-bounty.md`](specification-proof-bounty.md) | `NoxProofBounty` |
| [`specification-escrow.md`](specification-escrow.md) | `NoxChunkEscrow` and `NoxDepositForwarder` |
| [`specification-shield.md`](specification-shield.md) | `NoxShieldPool` |
| [`specification-tpm-challenge.md`](specification-tpm-challenge.md) | `NoxTpmChallenge` |
