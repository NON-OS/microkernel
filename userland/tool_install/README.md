# tool_install

`install-cli` is the NONOS installer as a command-line program: it lists the disks the block
drivers serve, writes a whole NONOS disk to the one named, reads every sector back and prints a
receipt. The layout, the block client and the confirmation word come from the crates the desktop
installer uses (`nonos_disk`, `nonos_blk_client`), so the two agree about a disk. It is a std
program (`Capsule.mk:8`). The page for people is
[`docs/install/install-to-disk.md`](../../docs/install/install-to-disk.md).

## Commands

```
install                          list the disks and what each holds (also: install list)
install write <word>             erase the disk whose word that is and install
        --yes                    skip the typed confirmation of the disk
        --reboot                 restart when the read-back and the TPM question are done
install remove <word>            remove NONOS from the disk whose word that is
        --yes                    skip the typed confirmation
```

The program names itself `install` in its usage lines (`src/cli/mod.rs:34-58`); flags are read
anywhere after the command. The word is the one the list prints beside each disk.

| Exit | When |
|---|---|
| 0 | done, or not confirmed (`src/cli/write.rs:92`, `src/cli/remove.rs:55`) |
| 1 | usage (`src/cli/mod.rs:39`, `:48`, `:54-56`) |
| 2 | no disk served (`src/cli/list.rs:31-32`), no disk or two disks for the word (`src/cli/write.rs:38-46`), a disk not offered or with 4096-byte blocks (`src/cli/write.rs:51-56`) |
| 3 | the image, the files under `/linux`, the entropy, the plan or the write failed, or a removal was refused or stopped (`src/cli/write.rs:61-85`, `src/cli/run.rs:50`, `src/cli/remove.rs:45-46`, `:67`) |
| 4 | the read-back failed (`src/cli/run.rs:62`, `:70`), or the restart `--reboot` asks for was refused (`src/cli/receipt.rs:56-59`) |

## The list

`src/cli/list.rs` prints one row a disk under `word disk size bus holds`. With Intel RST/VMD on in the
firmware, it first says so: `Intel RST/VMD is on: set the BIOS storage mode to AHCI (or
turn VMD off), then start from this stick again` (`src/cli/list.rs:27-28`). With no disk at all it
says `no block driver is serving a disk on this boot` and exits 2. A word two disks share is
flagged, since `write` refuses it. The disk the machine booted from is left off the list
(`nonos_blk_client/src/disks/scan.rs`).

## What `write` does

`src/cli/write.rs`, in order:

1. Takes the one disk the word names: none, or more than one, and nothing is written
   (`src/cli/write.rs:33-46`). A disk not offered, or one with 4096-byte blocks, is refused.
2. Loads the running image from the kernel (`src/cli/source.rs`): the loader, the kernel, the
   boot trailer, the boot-root record and, when there are, the kernel approval and the floor
   approval (`src/cli/source.rs:50-58`). Without the trailer or the boot-root record it stops:
   a disk without them would not boot.
3. Gathers what this boot carries into the store of the new disk through `std::fs`, which on
   NONOS is the vfs (`src/cli/carry.rs:32-51`). Files under `/linux` it cannot tell from the
   image, by the vfs kept-folder answer (`src/cli/vfs_kept.rs:43`), stop it with nothing
   written (`src/cli/write.rs:71`).
4. Takes entropy for the disk identifiers and plans the disk with `nonos_disk::plan_install`,
   which asks the tools gate: on a refusal the disk is planned without the toolchains partition
   and `toolchains   <why>` is printed (`src/cli/write.rs:89`). A disk too small is refused
   here, before anything is typed.
5. Prints the disk and every region the plan erases and asks for the word typed back
   (`src/cli/confirm.rs`). A NONOS disk is said to lose its store and data volume.
6. Writes in 4 MiB steps (`src/cli/run.rs:26`) and reads everything back, a line every ten
   percent (`src/cli/run.rs:80-87`). The disk under it is checked before every write, so a disk
   swapped after the confirm takes no more bytes. The toolchains are copied and read back
   before the store and the table, or left out or cleared with why (`src/cli/run.rs:44-47`). A
   stop says what the disk took (`src/cli/stopped.rs:23`).
7. Prints the receipt (`src/cli/receipt.rs:26-47`): bytes written and verified, what became of
   the toolchains, the disk GUID, where each region lies, the store file count and the FAT32
   geometry, ending `NONOS is on the disk and every sector written read back as written.`
8. Offers to take ownership of the TPM of the computer, only when its state answers, the floor pair
   belongs to the loader and neither authorisation is set (`src/cli/tpm_owner.rs:33-40`). It seals
   only on `yes` typed back; `--yes` never answers it (`src/cli/tpm_owner.rs:42-60`).
9. With `--reboot`, says `restarting` and asks the `power` service for the restart
   (`src/cli/receipt.rs:56-59`); only a refusal comes back.

## What `remove` does

`src/cli/remove.rs`, in order:

1. Takes the disk by its word as `write` does (`src/cli/pick.rs`).
2. Reads its table with `nonos_disk::removal` and writes nothing unless it holds the NONOS
   partitions alone, the tools partition included when it is where an update keeps it
   (`nonos_disk/src/remove/plan.rs:64-69`). A disk with another system on it is never touched.
3. Prints what it clears and what it keeps (`src/cli/remove.rs:49-53`) and takes the word typed
   back unless `--yes`.
4. Clears the head of the ESP, the store header, the plan and key header, the header ring of the
   data volume, the list of the tools partition when there is one, the backup table and the
   primary table, in that order (`nonos_disk/src/remove/plan.rs:73-80`). Cut short, it can be
   run again (`src/cli/remove.rs:67`).

It is not a secure wipe: every other sector stays as it was. The firmware boot entry the loader
added stays; firmware passes over it to the next (`src/cli/remove.rs:63`).

## Rights and endpoints

`CAPSULE_REQUIRED_CAPS := 0x04008059` (`Capsule.mk:23`): CoreExec, IPC, Memory, FileSystem
(what it carries comes through vfs), DeviceEnum (the read of the running image is gated on it)
and StoreWrite (raw sectors answer only the kernel and its holder). `0x100`, Debug, is optional
and installed only on a `capsule-serial-debug` build (`Capsule.mk:26`). It holds no graphics
bit: it draws nothing. Its peers are the storage drivers, `net.dns`, `net.sockets`, `policy`,
`power` and `vfs_pool` (`Capsule.mk:27`). The kernel grants it `CLI_CAPS`
(`src/userspace/capsule_install/spawn.rs`); the desktop installer gets those with Crypto and
its two display bits (`src/userspace/capsule_install/spawn.rs:62-65`).

Service `service:4934:tool.install`, reply `reply:4935:endpoint.tool.install.reply`
(`Capsule.mk:16-17`).

## Build and start

The kernel embeds it under the feature `nonos-capsule-install-cli` and registers it by hand as
`tool.install` (`src/userspace/tool_capsules/apps.rs`), not through `userland/apps.list`. It
starts only through the named run of the kernel, which refuses it with `EROFS` when setup keeps
nothing on a disk (`src/userspace/tool_capsules/run.rs:47-48`).

## Not done yet

- No user command starts `tool.install` at this commit: the Terminal `install` builtin goes to
  the market installer (`userland/capsule_terminal/src/jobs/classify_builtin.rs:54`). The
  spawn proof capsule names the service (`userland/capsule_spawn_proof/src/local_build/child.rs`).
- The test in the crate covers what a stop says (`src/cli/stopped.rs:43`). Picking the one disk,
  the power ports, the spawn rights and the refusal when setup keeps nothing are tested in `blk_client_proofs`,
  `power_proofs`, `spawn_bound_proofs` and `recovery_proofs`.
