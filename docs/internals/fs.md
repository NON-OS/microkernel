# fs

`src/fs/` is the kernel side of storage: the authenticated-encrypted on-disk data volume, and the spawn entries of the vfs and ramfs capsules. Files a program opens are served by those capsules in userland; the kernel keeps only the data volume, which it reaches through the `MkData*` and store syscalls. The volume is built in three layers, from sealed sectors up to a mountable, passphrase- or TPM-keyed volume.

Everything written to disk is sealed. The sector layer is an AEAD over raw blocks; the volume layer owns the keys and binds them to a passphrase or the TPM machine key.

## The three encryption layers

```mermaid
flowchart TB
    app["MkData* and store syscalls"] --> vol["blockfs_volume<br/>passphrase / TPM-sealed keys"]
    vol --> bfs["blockfs<br/>superblock, dirs, file streams"]
    bfs --> cb["cryptoblock<br/>AEAD-sealed sectors"]
    cb --> crypto["crypto AEAD<br/>(ChaCha20-Poly1305)"]
    vol --> keys["key sealing"]
    keys --> tpm["security::tpm::machine_key"]
    keys --> kr["security::keyring_capsule"]
```

A data operation enters through the `MkData*` syscalls (`src/syscall/microkernel/data/`). The data volume (`blockfs_volume`) mounts a `blockfs` filesystem (superblocks, directories, file streams) which stores its blocks through `cryptoblock`, the layer that AEAD-seals each sector with a key. The volume layer derives and seals that key: to a passphrase, or to the TPM machine key.

The open volume sits behind a trip lock, `VOLUME` (`src/fs/blockfs_volume/state.rs`): one writer or any number of readers, held across the round trips of the disk. A caller waiting for it rests rather than spins, and a holder killed asleep in a round trip is swept by the next caller. As a writer leaves, given or swept, what it left held for the device is dropped unsent (`cryptoblock::drop_held`). Every disk operation moves the in-memory mount before it writes, and writes a block before anything points at it, so a writer swept at any request leaves a volume the next writer and a reboot go on from (`userland/kernel_proofs/src/volume_kill/`). An open takes the write hold from its last check to its install, and `write_or_create` is one hold. The volume goes back to empty only when keeping turns on and the volume held in memory is dropped (`src/fs/blockfs_volume/keep_switch.rs`).

## The subtree

```
src/fs/
  mod.rs
  cryptoblock/      the AEAD-sealed sector layer: seal, open, read, write, epoch, window
  blockfs/          the on-disk fs: superblock, node, dir, tree, file streams
  blockfs_volume/   the user-facing volume: create, format, mount, passphrase, key_seal, import
  ramfs_capsule/    spawn entry and embedded image of the ramfs capsule
  vfs_capsule/      spawn entry and embedded image of the vfs capsule
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `seal` | [`src/fs/cryptoblock/seal.rs:26`](../../src/fs/cryptoblock/seal.rs#L26 "seal") | AEAD-seal a sector. |
| `open` / `open_into` | [`src/fs/cryptoblock/open.rs:24`](../../src/fs/cryptoblock/open.rs#L24 "open") / `:36` | Open (decrypt) a sealed sector. |
| `read` / `write` (sector) | [`src/fs/cryptoblock/read.rs:26`](../../src/fs/cryptoblock/read.rs#L26 "read") / `write.rs:21` | Read/write by LBA with a key. |
| `write_deferred` / `flush_held` / `drop_held` | [`src/fs/cryptoblock/write_deferred.rs:32`](../../src/fs/cryptoblock/write_deferred.rs#L32 "write_deferred") / `:44` / `:54` | Seal a sector and hold it in a run of up to 64 consecutive sectors, sent as one device request; send what is held; drop, unsent, what a writer leaving the volume left held. A run is moved out of its lock before it is sent (`pending.rs`, `pending_send.rs`), so a sender asleep or killed in that round trip holds no lock. |
| `passphrase_volume` | [`src/fs/blockfs_volume/passphrase.rs:34`](../../src/fs/blockfs_volume/passphrase.rs#L34 "passphrase_volume") | Create or unlock a passphrase-keyed volume. |
| `mount_volume` | [`src/fs/blockfs_volume/mount_volume.rs:29`](../../src/fs/blockfs_volume/mount_volume.rs#L29 "mount_volume") | Mount a volume by key id. |

## Wiring

- **Calls into [crypto](crypto.md):** every seal: `cryptoblock` uses ChaCha20-Poly1305 (`seal.rs:19`), and the volume key sealing uses the ChaCha AEAD and the RNG.
- **Calls into [security](security.md):** the volume key is sealed to `security::tpm::machine_key` and managed through `security::keyring_capsule` (`blockfs_volume/error.rs:26-27`).
- **Called by:** the [syscall](syscall.md) `microkernel/data/` and store handlers, process exit (`process/exit/purge.rs`), [userspace](userspace.md) init, and [hardware](hardware.md) `block_device`.

## See also

- [Memory and paging](../kernel/memory-and-paging.md) and the data-volume behavior pages under [Security](../security/README.md).
- [Device secrets and keys](../security/device-secrets-and-keys.md): the TPM machine key the volume seals to.
- [crypto](crypto.md): the AEADs and KDFs underneath.
- [hardware](hardware.md): the block device the volume sits on.
