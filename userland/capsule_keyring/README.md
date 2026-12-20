# capsule_keyring

## Role

`capsule_keyring` is the in-memory key store: it keeps key records for the
capsules that own them, holds the wallet Ethereum and NOX keys, signs with
them, and seals the account of the wallet into a vault record that survives a reboot.
It ships and is spawned at init; it is not parked. The capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md),
and the wallet page is
[docs/using/wallet.md](../../docs/using/wallet.md).

```text
client capsule (wallet, login, ...)
    |
    | keyring IPC, service:4098:keyring
    v
keyring -- resolve_caller --> in-memory store, 128 keys, 16 per owner
    |                             |
    |                             `-- CryptoMachineKey -> nonos_vault seal
    `-- reply on reply:4099:endpoint.4294967298
```

## Parts

- [The microkernel and interface contracts](docs/interface.md)
- [The lock screen verifier, agent allowances and typed-data signing](docs/operations.md)
- [Authority and the developer key](docs/developer_key.md)
- [Privacy, lifecycle, failures, wire, state, rules and release](docs/release.md)

## Explicit non-goals today

No hardware secure element or remote sync. The passphrase of the lock screen is
entered in the trusted band of the shell and only checked here. The vault blob is stored
by the wallet, not here. The capsule serves no on-disk key file.

## Verification

- Build: `make -B nonos-mk-keyring`; sign through the shared capsule rules.
- Host proofs: `userland/wallet_proofs` (`keyring_lock_tests.rs` for the lock
  verifier and its gate), `userland/lock_proofs` and `userland/devkey_proofs`
  for the developer key.
- Static gate: `bash nonos-ci/run-static-checks.sh`, including the mirror
  capability check.
