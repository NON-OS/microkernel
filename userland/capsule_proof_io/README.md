# capsule_proof_io

## Role

`capsule_proof_io` is the boot proof capsule: the smallest signed userland
process, spawned at boot through the verified path
([`entry.rs:65`](../../src/userspace/init/entry.rs#L65 "spawn_proof_io_capsule"),
[`spawn.rs:80`](../../src/userspace/capsule_proof_io/spawn.rs#L80 "spawn_verified")), which
checks a handful of syscall refusals from CPL 3 and exits
([`main.rs:78-124`](src/main.rs#L78-L124 "_start")). It asks no storage, graphics, network or
driver capsule for anything: its required capabilities are IPC and Memory alone
([Capsule.mk](Capsule.mk#L17 "CAPSULE_REQUIRED_CAPS")). The capsule catalog is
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

After a loop of 1024 clock reads it exercises five refusals: an unknown syscall number, an
unmapped pointer, an oversized debug line, the retired calls and `MkJob` on a process that is
not its child ([`main.rs:41`](src/main.rs#L41 "PASS"), [`main.rs:79-116`](src/main.rs#L79-L116 "mk_time_millis")),
not every refusal path. It is not a general syscall fuzzer. On x86_64 it measures no timing;
the aarch64 build goes on to an EL0 bench after its PASS line
([`main.rs:118-123`](src/main.rs#L118-L123 "target_arch")).
