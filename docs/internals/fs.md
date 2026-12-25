# fs

`src/fs/` is the kernel side of storage: the authenticated-encrypted data volume, and the spawn entries of the vfs and ramfs capsules ([`src/fs/mod.rs:17`](../../src/fs/mod.rs#L17 "blockfs")). Files a program opens are served by those capsules; the kernel keeps only the data volume, reached through the `MkData*` and store syscalls. It guarantees that every sector on disk is sealed with ChaCha20-Poly1305 under a fresh random nonce and AAD bound to its LBA, so a sector moved to another LBA or altered fails to open, and that a writer killed at any request leaves a volume the next writer and a reboot go on from.

## The layers

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    caller["capsule"] -->|MkData and store syscalls| vol["blockfs_volume under VOLUME"]
    vol -->|superblock, dirs, streams| bfs["blockfs"]
    bfs -->|plain 484-byte blocks| cb["cryptoblock"]
    cb -->|512-byte sealed sectors| dev["hardware block_device"]
    vol -->|key header| keys["volume key"]
    keys -->|TPM| tpm["security tpm machine_key"]
    keys -->|passphrase| argon["Argon2id KEK"]
    cb -->|tag mismatch| auth["AuthenticationFailed"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class caller ring3
    class vol,bfs,cb,dev,keys,argon ring0
    class tpm trusted
    class auth refused
```

## The sealed sector

A sector is 512 bytes: a 12-byte nonce, then the ciphertext of a 484-byte plain block and its 16-byte tag ([`src/fs/cryptoblock/constants.rs:20`](../../src/fs/cryptoblock/constants.rs#L20 "PLAIN_BLOCK_BYTES")). The LBA binding is enforced in `seal`, where the AAD is the 16-byte prefix `NONOSCRYPTBLK001` followed by the LBA ([`src/fs/cryptoblock/seal.rs:41-49`](../../src/fs/cryptoblock/seal.rs#L41-L49 "nonce")):

```rust
    let mut nonce = [0u8; NONCE_BYTES];
    fill_random_bytes_secure(&mut nonce).map_err(|_| CryptoBlockError::NoRandomness)?;
    let mut aad = [0u8; 24];
    aad[..16].copy_from_slice(AAD_PREFIX);
    aad[16..].copy_from_slice(&lba.to_le_bytes());
    let sealed = aead_encrypt(key, &nonce, &aad, plain)
        .map_err(|_| CryptoBlockError::AuthenticationFailed)?;
    let mut sector = [0u8; SECTOR_BYTES];
    sector[..NONCE_BYTES].copy_from_slice(&nonce);
```

An unseeded RNG refuses the write with `NoRandomness`. `open_into` writes nothing to its output unless the tag matches ([`src/fs/cryptoblock/open.rs:36`](../../src/fs/cryptoblock/open.rs#L36 "open_into")). Both answer pending TLB shootdowns first, since a volume read or write can span thousands of sectors with interrupts masked.

## The volume lock

`VOLUME` is a trip lock: one writer or any number of readers, held across the disk round trips. A waiter rests rather than spins, and a holder that never runs again is swept by the next caller ([`src/fs/blockfs_volume/state.rs:44`](../../src/fs/blockfs_volume/state.rs#L44 "VOLUME"), [`src/services/lifecycle/trip_lock.rs:27`](../../src/services/lifecycle/trip_lock.rs#L27 "TripLock")). When a writer leaves, given or swept, `let_go` drops unsent what it held for the device, so no later caller sends a sector its own caller never sealed. A reused pid has every row of the old one purged at process purge ([`src/fs/blockfs_volume/state.rs:54`](../../src/fs/blockfs_volume/state.rs#L54 "forget_holder"), [`src/process/exit/purge.rs:25`](../../src/process/exit/purge.rs#L25 "forget_holder")).

Every disk operation moves the in-memory mount before it writes, and writes a block before anything points at it; the kill-at-any-request property is tested in `userland/kernel_proofs/src/volume_kill/`. An open takes the write hold from its last check to its install, and `write_or_create` is one hold.

`write_deferred` seals a block and holds it in a run of up to `RUN_SECTORS` (64) consecutive sectors, sent as one request; a run is moved out of its lock before it is sent, so a sender asleep or killed in the round trip holds no lock ([`src/fs/cryptoblock/write_deferred.rs:32`](../../src/fs/cryptoblock/write_deferred.rs#L32 "write_deferred"), [`src/fs/cryptoblock/pending.rs:37`](../../src/fs/cryptoblock/pending.rs#L37 "RUN_SECTORS")). The write epoch advances even on a refused send, since a failed send may have reached the disk in part.

## Keys

The key header sector, tagged `NONOSDK1`, names the mode: 1 TPM, 2 passphrase, 3 approved ([`src/fs/blockfs_volume/key_seal.rs:24`](../../src/fs/blockfs_volume/key_seal.rs#L24 "encode_key_header")). A passphrase is stretched with Argon2id under the salt and parameters in the header into the key that seals the volume key, answering shootdowns between segments ([`src/fs/blockfs_volume/passphrase_key.rs:26`](../../src/fs/blockfs_volume/passphrase_key.rs#L26 "stretch")).

## Interfaces

| Item | Where | What it does |
|---|---|---|
| `seal`, `open` | [`cryptoblock/seal.rs:26`](../../src/fs/cryptoblock/seal.rs#L26 "seal"), [`cryptoblock/open.rs:24`](../../src/fs/cryptoblock/open.rs#L24 "open") | Seal and open one sector. |
| `read`, `write` | [`cryptoblock/read.rs:26`](../../src/fs/cryptoblock/read.rs#L26 "read") | Read and write by LBA with a key. |
| `flush_held`, `drop_held` | [`cryptoblock/write_deferred.rs:48`](../../src/fs/cryptoblock/write_deferred.rs#L48 "flush_held") | Send what is held; drop it unsent. |
| `passphrase_volume` | [`blockfs_volume/passphrase.rs:34`](../../src/fs/blockfs_volume/passphrase.rs#L34 "passphrase_volume") | Create or open a passphrase-keyed volume. |
| `mount_volume` | [`src/fs/blockfs_volume/mount_volume.rs:32`](../../src/fs/blockfs_volume/mount_volume.rs#L32 "mount_volume") | Mount a volume by key id. |

Paths in the table are under `src/fs/`. Callers: the `syscall/microkernel/data/` handlers, process exit, userspace init, zerostate and `hardware/block_device`.

## Limits

- On a boot that keeps nothing yet, an installed disk volume is held in RAM and dropped, not copied, when keeping turns on ([`src/fs/blockfs_volume/keep_switch.rs:17`](../../src/fs/blockfs_volume/keep_switch.rs#L17 "RAM")).
- The kernel serves no file namespace; the vfs and ramfs capsules do.

## Check it yourself

```sh
cargo test --manifest-path userland/kernel_proofs/Cargo.toml volume_kill
cargo test --manifest-path userland/fs_proofs/Cargo.toml
```

See also: [Device secrets and keys](../security/device-secrets-and-keys.md), [crypto](crypto.md), [hardware](hardware.md).
