# nonos_allowance

What an agent may spend: the allowance of each agent (a NOX limit, the
recipients it may pay, the owner key it pays from), the check the keyring
makes before it signs the transfer of an agent, the log of every spend it
refused, and the wire of the allowance ops ([`src/lib.rs:17`](src/lib.rs#L17 "allowances")).
It is pure and has no dependencies ([`Cargo.toml`](Cargo.toml)).
`capsule_keyring` mounts it and so do [`allowance_proofs`](../allowance_proofs/README.md),
`agent_forge` and `seq_wire_proofs`, so the rule proved is the rule enforced.

## What it holds

| Module | Role |
|---|---|
| [`rule`](src/rule.rs#L48 "admits") | the one decision a payment turns on; the Lean extraction includes this file as it is |
| [`table`](src/table.rs#L26 "AGENTS") | the allowances: 32 agents, 1 to 16 recipients each, and the check a spend must pass |
| [`erc20`](src/erc20.rs#L21 "TRANSFER") | reads an ERC-20 `transfer(address,uint256)` call, the only call an agent payment may be |
| [`ask`](src/ask.rs#L23 "Ask") | what a spend asks to sign: recipient, amount, chain and the most it could pay in fees |
| [`refusal`](src/refusal.rs#L25 "Refusal") | why a spend was refused; the keyring adds the chain and the fee ceiling to the rule |
| [`log`](src/log.rs#L26 "KEPT") | the newest 64 refusals, each with a number that only grows |
| [`wire`](src/wire.rs#L37 "OP_ALLOW"), [`client`](src/client.rs#L28 "allow"), [`wire_refused`](src/wire_refused.rs#L25 "parse_refused") | ops 50 to 53 (`ALLOW`, `SPEND`, `REFUSED`, `REVOKE`); a frame a byte short or long is refused |

The rule, [`src/rule.rs:48-56`](src/rule.rs#L48-L56 "admits"):

```rust
pub fn admits(named: bool, spent: u128, amount: u128, limit: u128) -> Result<(), Refusal> {
    if !named {
        return Err(Refusal::Recipient);
    }
    match spent.checked_add(amount) {
        Some(total) if total <= limit => Ok(()),
        _ => Err(Refusal::OverLimit),
    }
}
```

The owner must have named the recipient, and the payment added to what the
agent already paid must neither overflow nor pass the limit. The Lean model
of it is in `verification/extraction/lean/NonosExtraction/AllowanceRule.lean`.

## Run it

The crate has no tests of its own: `cargo test` on it ran 0 tests on
2026-12-14. Its tests are in [`allowance_proofs`](../allowance_proofs/README.md):

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/allowance_proofs/Cargo.toml
```

Run on 2026-12-14: 24 tests passed, 0 failed.

## Limits

It decides and records; it signs nothing and sends nothing. The keyring
owns the keys and the signature. The `Cargo.toml` header speaks of three
allowance ops; the wire defines four ([`src/wire.rs:42`](src/wire.rs#L42 "OPS")).
NOX contracts are unaudited.
