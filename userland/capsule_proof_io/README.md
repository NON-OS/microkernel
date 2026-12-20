# capsule_proof_io

## Role

`capsule_proof_io` is the boot proof capsule: the smallest signed userland
process, spawned at boot through the verified path, which checks a handful of
syscall refusals from CPL 3 and exits. It depends on no storage, graphics,
network or driver capsule. The capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md).

```text
kernel init
    |
    | verified spawn
    v
proof_io -- raw syscalls --> expected errnos
    |
    `-- MkDebug line, MkExit status
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist and verification](docs/release.md)

## Explicit non-goals today

It exercises the five refusals above, not every refusal path. It is not a
general syscall fuzzer and measures no timing or performance.
