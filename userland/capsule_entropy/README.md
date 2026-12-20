# capsule_entropy

## Role

`capsule_entropy` is the userland entropy service: the process that reads the
CPU random source on request and returns the bytes over IPC. Its main client
is the kernel. The generator behind the `CryptoRandom` syscall
(`src/security/entropy_capsule/fast.rs`) takes its seed from this capsule and
reseeds from it after each MiB of output. The capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md).

```text
CryptoRandom caller
    |
    v
kernel fast generator (ChaCha20)
    |
    | entropy IPC, on first seed and every 1 MiB
    v
entropy -- source::fill --> RDRAND (x86_64) / crypto_random (aarch64)
    |
    `-- reply on reply:4101:endpoint.4294967299
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state, rules and release](docs/runtime.md)

## Explicit non-goals today

No hardware driver, persistent seed file, TPM integration, remote entropy
source, cryptographic API or key generation policy lives here.

## Verification

- Build: `make nonos-mk-entropy`; sign: `make nonos-mk-entropy-sign`.
- Static gate: `bash nonos-ci/run-static-checks.sh`.
- The op ids, bounds and `NOEN` header in `src/protocol/types.rs` are the whole
  contract and are mirrored by `src/security/entropy_capsule`.
