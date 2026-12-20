# capsule_crypto

## Role

`capsule_crypto` is the userland cryptographic operation capsule: the process
the kernel forwards most crypto syscalls to, so hashing, signature
verification, AEAD, X25519, HMAC and HKDF for capsules run here and not in
kernel code. It computes every primitive in its own address space and makes no
crypto syscall of its own. The capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md).

```text
capsule
    |
    | Crypto* syscall
    v
kernel client (src/security/crypto_capsule)
    |
    | crypto IPC, service:4102:crypto_pool
    v
crypto -- dispatch --> hash / verify / AEAD / X25519 / HMAC / HKDF
    |
    `-- reply on reply:4103:endpoint.4294967300
```

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [Privacy and persistence, the runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

No filesystem key store, TLS stack, certificate database, hardware accelerator
driver, network protocol or persistent audit log lives in this capsule. It does
not generate or hold keys and does not serve `CryptoRandom`.

## Verification

- Build: `make nonos-mk-crypto`; sign: `make nonos-mk-crypto-sign`.
- Static gate: `bash nonos-ci/run-static-checks.sh`.
- The op ids, bounds and `NOCX` header in `src/protocol/types.rs` are the whole
  contract and are mirrored by `src/security/crypto_capsule`.
