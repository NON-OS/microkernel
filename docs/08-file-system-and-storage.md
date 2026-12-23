# 8. File system and storage

A NONOS boot keeps nothing on disk until the person chooses to keep things.
When it does keep, every sector of the data volume is sealed with
ChaCha20-Poly1305 under a key that is never stored in the clear. The
capsule store, kept on the same disk outside the volume, is not under that
seal: a record there is plain unless its own capsule seals it. Programs
reach files through the file service capsule, `capsule_vfs`, which asks the
kernel for the tree each sender may reach.

## 8.1 What is kept, and where

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    b["boot<br/>keeping off"]:::ring0
    l["live stick<br/>volume in RAM"]:::ring0
    i["installed disk<br/>volume in RAM until keeping"]:::ring0
    k["policy capsule<br/>Persistent turns keeping on"]:::ring3
    d["disk volume opened<br/>RAM volume dropped, not copied"]:::ring0
    s["sealed sectors<br/>ChaCha20-Poly1305, LBA in the AAD"]:::trusted
    b -->|"boots from a live stick"| l
    b -->|"boots an installed disk"| i
    i -->|"the person chose to keep, now or at setup"| k
    k -->|"keeping on"| d
    d -->|"every write"| s
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
```

Keeping starts off at every boot. Only the policy capsule the kernel
spawned, by its pid and while it runs, turns it on, and only on; nothing
turns it off within the boot ([`keep_rule.rs:40`](../src/security/zerostate/keep_rule.rs#L40 "may_arm")).
It does so when `Persistent` becomes true: the person picks a mode that
keeps at setup, or a later boot restores that kept choice. On a boot that
keeps nothing, the file service refuses each persist with EACCES and lets
only a wipe of a record the disk already holds through. The kernel store
write checks the same thing itself, so the promise does not rest on the
file service alone ([`src/security/zerostate/keep.rs:66`](../src/security/zerostate/keep.rs#L66 "store_write_allowed")).
An installed disk volume is opened only on a boot that keeps. Before that
the volume is in RAM, and it is dropped, not copied, when keeping turns on
([`src/security/zerostate/volume_rule.rs:35`](../src/security/zerostate/volume_rule.rs#L35 "place")).

## 8.2 A sealed sector

Each 512-byte sector holds a 12-byte random nonce, a 16-byte tag and 484
bytes of data ([`src/fs/cryptoblock/constants.rs:20`](../src/fs/cryptoblock/constants.rs#L20 "PLAIN_BLOCK_BYTES")).
The associated data is a fixed prefix and the sector number within the
volume, so a sector moved to another place in the volume does not open ([`src/fs/cryptoblock/seal.rs:26`](../src/fs/cryptoblock/seal.rs#L26 "seal")).
A sector written back to the same place with older contents does open:
nothing in the seal records which write is newest.
Nothing is written to the reader unless the tag matches
([`src/fs/cryptoblock/open.rs:36`](../src/fs/cryptoblock/open.rs#L36 "open_into")).

## 8.3 The volume key

| Header says | Key |
|---|---|
| machine, new format | a random key, wrapped under a key the TPM gives only to a kernel the release signed, on this firmware, bootloader and Secure Boot state (PCRs 0, 4 and 7); a signed kernel update keeps it, a firmware, bootloader or Secure Boot change does not (a new bootloader needs a handover) ([`key_pick.rs:46`](../src/fs/blockfs_volume/key_pick.rs#L46 "fresh"), [`key_wrap.rs:35`](../src/fs/blockfs_volume/key_wrap.rs#L35 "wrap"), [`consts.rs:42`](../src/security/tpm/device_secret/consts.rs#L42 "MACHINE_PCRS")) |
| machine, old format, or formatted on a boot with no approval | derived from the TPM under PCRs 0, 4, 7 and 9 as they are, never stored; new with every kernel, firmware, bootloader or Secure Boot change ([`key_pick.rs:37`](../src/fs/blockfs_volume/key_pick.rs#L37 "legacy"), [`pcrs.rs:24`](../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS")) |
| passphrase | the volume key sealed under Argon2id of the passphrase; the TPM is not asked ([`passphrase_key.rs:26`](../src/fs/blockfs_volume/passphrase_key.rs#L26 "stretch")) |

A refusal to open is logged with its reason; nothing is formatted over data
([`open_machine.rs:36`](../src/fs/blockfs_volume/open_machine.rs#L36 "open_machine_volume")).

## 8.4 Who reaches which files

The file service asks `MkFileRoot` for the sender of each request. A program
built on this machine, or started under an enrolled release root, is held to
the root its parent asked for, which must lie inside the root of the parent; a
process with no root answers 0 and may reach the whole store. A pid with no
live process answers ESRCH, and the service refuses the request
([`src/syscall/microkernel/process/file_root.rs:37`](../src/syscall/microkernel/process/file_root.rs#L37 "sys_file_root")).
Only the process itself and the process group holding the `vfs_pool`
endpoint may read a root ([`rules_admit.rs:84`](../src/security/local_build/rules_admit.rs#L84 "may_read_root"));
any other caller gets EPERM for a live pid, but ESRCH for a dead one, so
whether a pid is live is not secret.

## 8.5 Limits

- The file service enforces file roots. The kernel answers where a process
  is held, but does not check each file request itself.
- A volume keyed by the machine key (PCRs 0, 4, 7 and 9) does not open
  after a kernel update or any firmware, bootloader or Secure Boot change.
  A boot with no release approval formats a new volume under this key.
- Rollback is not detected. An older copy of a sector, or of the whole
  volume, written back to the disk opens, and the header ring mounts the
  newest generation it finds ([`ring_pick.rs:38`](../src/fs/blockfs/ring_pick.rs#L38 "pick")).
- Each write draws a random 96-bit nonce under the one volume key, which is
  never changed. After about 2^32 sector writes the chance of a repeated
  nonce is no longer negligible, and a repeat exposes those two sectors and
  lets their tag be forged.
- The capsule store outside the volume is plain, and its table digests have
  no key: the setup answers, consent records and trusted keys kept there are
  only as safe as the disk is from someone who can write it.
- The floor shadow, the highest rollback index this disk accepted, lies
  plain in the key header outside every seal ([`shadow_field.rs:26`](../src/fs/blockfs_volume/shadow_field.rs#L26 "SHADOW_AT")).
  Anyone who can write the disk can raise it and stop every kernel from
  booting, or clear it and leave only the TPM floor.
- A passphrase volume uses Argon2id with 64 MiB, 3 passes and 4 lanes
  ([`params.rs:30`](../src/crypto/util/argon2/params.rs#L30 "RECOMMENDED")); a
  copy of the disk can be attacked offline at that cost, so a weak
  passphrase falls.
- The RAM volume is sealed under a key held in the same RAM, so a cold-boot
  or DMA read of memory gets both. The volume key of an open disk volume
  stays in kernel memory for the whole boot.
- A boot that keeps nothing loses every file at power off, by design.
- More: [privacy](security/privacy.md), [measured boot and the TPM](security/measured-boot-and-tpm.md).

## 8.6 Check it yourself

```
grep -n "BYTES" src/fs/cryptoblock/constants.rs     # 512, 12, 16, 484
grep -n "fn may_arm" -A3 src/security/zerostate/keep_rule.rs
```
