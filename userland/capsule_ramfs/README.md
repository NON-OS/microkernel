# capsule_ramfs

## Role

`capsule_ramfs` is the volatile in-memory file capsule. It provides a small
file namespace to other capsules without putting filesystem policy back into
the kernel and without touching persistent storage. In the kernel,
`is_capsule_path` routes `/ram` and below to it, so a process `/ram` files
are opened through the client of the kernel (owner 0). Each file is sealed
in memory under its own key. The page is
[Storage](../../docs/drivers/storage/README.md).

```text
client capsule
    |
    | file IPC
    v
ramfs -- in-memory store --> volatile file bytes
    |
    `-- reply over IPC
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist and verification](docs/release.md)

## Explicit non-goals today

No disk backing, journaling, fsck, permissions database, encryption-at-rest,
mount stack, block driver, or persistent namespace is implemented here.
