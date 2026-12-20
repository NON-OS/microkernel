# ADR 0014: the file layer and disk discovery move to a storage capsule

**Status:** accepted, 2026-12-20. Design only: this record changes no code. The volume setup record, volume rollback and the floor shadow stay in ring 0 as they are; no unit of this record changes them.

How to read it. A sentence about the tree cites the file and line it rests on, on main at 75ffc1035. A sentence marked "proposed" describes code that does not exist. A count comes with the command that produced it.

## Context

Storage in ring 0 holds 7,551 code lines: `src/hardware/block_device` 2,796, `src/fs/blockfs` 1,767, `src/fs/blockfs_volume` 2,390, `src/fs/cryptoblock` 598 (`grep -cvE '^\s*(//|$)'` per directory, d92fe4b52, 2026-12-20). The disk drivers already run in ring 3.

## What the code does today

1. **Cryptoblock seals every sector** under BlockFS ([`src/fs/cryptoblock/mod.rs:17`](../src/fs/cryptoblock/mod.rs#L17 "Cryptoblock")).
2. **BlockFS is the file layer** of the mounted volume: files, import and the keys ([`src/fs/blockfs_volume/mod.rs:17`](../src/fs/blockfs_volume/mod.rs#L17 "mounted BlockFS volume")).
3. **The GPT is read and searched in ring 0** for the partitions of NONOS and the one the machine booted from ([`src/hardware/block_device/gpt/mod.rs:17`](../src/hardware/block_device/gpt/mod.rs#L17 "GPT")).
4. **The kernel decides who reaches a disk**: a driver, the holder of the store, or the volume I/O the kernel does itself; any other capsule is refused ([`src/hardware/block_device/volume_rule.rs:17`](../src/hardware/block_device/volume_rule.rs#L17 "Who the block clients serve")).

## Decision

Proposed:

1. **Stays in ring 0:** cryptoblock and every key, the volume window and the rule of who reaches which sectors, the volume setup record, volume rollback and the floor shadow, and volume format.
2. **Moves to `capsule_storage`:** the file layer of BlockFS (directories, files, import streams, list and remove) above a sealed-sector interface, and disk discovery with the GPT reader, which only proposes a volume.
3. **The interface.** The capsule reads and writes sealed sectors by volume-relative index through one call; the kernel seals, opens and bounds each index to the window of the volume it opened. The capsule proposes a disk and a start; the kernel opens the volume only when its key header at that place authenticates under the kernel key.
4. **The data calls** (`FileSystem`, `StreamImport`) become requests to the capsule, gated by the same capabilities; each old call retires once no capsule uses it.

## Why the kernel no longer trusts the answer

- A bug in the file layer runs in ring 3 and sees only plaintext of the volume it was opened for; it holds no key and cannot name a sector outside the window.
- A wrong or hostile GPT answer can only point the kernel at the wrong place. The kernel opens a volume only when the authenticated key header is there, so a false answer opens nothing and cannot steer a write outside a volume the kernel itself verified.
- Format stays in ring 0 because there is no header yet to verify: a capsule choosing where to create a volume would choose what the kernel overwrites.
- What is not protected: a buggy file layer can corrupt or lose the files of its own volume. Integrity of each sector is the seal of cryptoblock; consistency of the tree above it becomes the duty of the capsule and its proof crate.

## Limits

- The interface replaces in-kernel calls with IPC on every file operation; the booted suites measure the cost before a unit lands.
- Proof crates that mount these files today (`fs_proofs`, `kernel_proofs`, `rng_callers_proofs`, `tpm_enroll_proofs`) and the extraction families under `verification/extraction/tree` that name them (6 lines, `grep -rn 'blockfs_volume\|block_device/gpt\|fs/blockfs/'`) are retargeted in the same unit, never weakened.

## Check it yourself

- `grep -rln 'fs/blockfs\|block_device/gpt' userland/*_proofs` lists the proof crates.
- Each unit: every shipped kernel profile, `bash nonos-ci/local-checks.sh origin/main`, `python3 tools/nonos-tcb` down or equal, fuzz targets for the GPT reader and the BlockFS directory reader, a booted run on Nil that mounts, writes, reboots and reads back.
