# capsule_shield

`nonos.shield`, the NOX Shield wallet the phone apps run, as the service the
NONOS wallet window calls. It holds one `Wallet` of the phones' core
([`userland/shield_core`](../shield_core/README.md)) and answers the window
over IPC. For the shielded pool on mainnet it opens the pool account from the
recovery words, reads the pool, writes the calls of a deposit, and proves
private payments, inserts and withdrawals on this machine; the account of the
wallet sends them. A development image also has the older pool on Sepolia, with
its landers and its own sending; a release refuses each request of it. The side of the window is
[`capsule_wallet_nonos`](../capsule_wallet_nonos/README.md); the wire between
them is [`shield_wire`](../shield_wire).

## Parts

- [The microkernel contract, who may call it, and the wire format](docs/wire.md)
- [Keys and secrets, the network, and the prover](docs/secrets.md)

## Verification

- `shield_core` tests and pinned production vectors
  (`cargo test --release` in `userland/shield_core`, and its README for the
  vectors).
- `shield_wire` tests, and `wallet_proofs` for the side of the window.
- `nix build .#capsule-shield` builds it hermetically.
- On a boot: `[SHIELD] capsule spawned` from init, and the window Shield
  screen opening (docs/TESTING-LOCALLY.md).
