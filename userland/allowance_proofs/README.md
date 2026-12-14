# allowance_proofs

Host proofs for agent allowances as the keyring keeps them, on the real `nonos_allowance` source and on the list of callers of the keyring, mounted from [`capsule_keyring`](../capsule_keyring/README.md) ([`Cargo.toml:4`](Cargo.toml#L4 "nonos_allowance"), [`src/lib.rs:20`](src/lib.rs#L20 "allowance_callers")). They show that an agent asked to pay past its limit, or to pay anyone its owner did not name, is refused and the refusal kept; that only a NOX transfer is ever a payment; and that the wire frames read back as written. Agents and allowances are described in [agents](../../docs/using/agents.md).

## What it holds

| Path | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `callers`, the list of who may ask each allowance op, by path |
| [`src/tests/`](src/tests/mod.rs) | the tests below; `nonos_allowance` is a path dependency ([`Cargo.toml:20`](Cargo.toml#L20 "nonos_allowance")) |

## What it proves

| File | Property |
|---|---|
| [`spend_tests.rs`](src/tests/spend_tests.rs) | an overspend is refused and kept; no allowance, no payment; allowing again never clears what was spent; an amount past any limit is refused, not wrapped; 1 to 16 recipients, 32 table slots ([`spend_tests.rs:106`](src/tests/spend_tests.rs#L106 "an_amount_past_any_limit_is_refused_not_wrapped")) |
| [`chain_fee_tests.rs`](src/tests/chain_fee_tests.rs) | an allowance for one chain is refused on another; a fee past the ceiling, a zero payment, a tip above the max fee are refused ([`chain_fee_tests.rs:60`](src/tests/chain_fee_tests.rs#L60 "an_allowance_for_one_chain_is_refused_on_another")) |
| [`payment_tests.rs`](src/tests/payment_tests.rs) | only exactly `transfer(address,uint256)` to the token, with no ether, is a payment ([`payment_tests.rs:33`](src/tests/payment_tests.rs#L33 "anything_but_exactly_a_transfer_is_none")) |
| [`expiry_tests.rs`](src/tests/expiry_tests.rs) | an expired allowance pays nothing; a full table lets go of the expired only; only the owner revokes ([`expiry_tests.rs:72`](src/tests/expiry_tests.rs#L72 "only_the_owner_revokes_and_a_revoked_agent_pays_nothing")) |
| [`caller_tests.rs`](src/tests/caller_tests.rs) | each op has its callers and no others: only a wallet sets one, no pid 0 ([`caller_tests.rs:38`](src/tests/caller_tests.rs#L38 "each_op_has_its_callers_and_no_others")) |
| [`wire_tests.rs`](src/tests/wire_tests.rs) | frames read back as written; a byte too many or too few is refused; each refusal has its status ([`wire_tests.rs:73`](src/tests/wire_tests.rs#L73 "each_refusal_has_its_status")) |
| [`log_tests.rs`](src/tests/log_tests.rs) | the refusal log keeps the newest 64, numbered upward ([`log_tests.rs:23`](src/tests/log_tests.rs#L23 "the_log_keeps_the_newest_and_numbers_them")) |

## Run it

```sh
cargo test --manifest-path userland/allowance_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-allowance_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 24 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- No transaction is sent and no chain is contacted; the tests stop at the keyring decision.
- NOX contracts are unaudited and no Agora contract is deployed; these proofs say nothing about either.
