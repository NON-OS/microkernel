# capsule_vfs

## Role

`capsule_vfs` is the file store of the desktop, the `vfs_pool` service. it holds
every file the desktop and its apps see in its own heap, as a flat table of
named records, and it is the one capsule that reads and writes the capsule
store on disk. files live in RAM and vanish at power off unless they are
written to the store. the page is
[Storage](../../docs/drivers/storage/README.md).

```text
application capsule (app_skeleton::clients::vfs, std::fs through nonos_rt)
    |
    | VFS IPC, service:4104:vfs_pool
    v
vfs_pool -- in-RAM file table, handles, journal, search
    |
    | MkStoreRead / MkStoreWrite (StoreWrite)
    v
capsule store on the NONOS disk (NONOSTR1 container at LBA 256)
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

- the store appends new names and replaces a payload only with one of the same
  length; a changed length under the same name gets `EEXIST`.
- a removal frees no disk space; only a later replacement reuses gaps.
- the on-disk store holds `MAX_ENTRIES` (512) entries, `MAX_TOTAL_BYTES`
  (96 MiB) loaded whole into the heap, and `STREAMED_MAX_BYTES` (20 MiB)
  streamed from the device (the wallpaper collection).
- no journaling filesystem and no encryption at rest in this capsule; the
  sealed data volume is that of the kernel.
