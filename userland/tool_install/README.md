# tool_install

`install-cli` is the NONOS installer as a command-line program: it lists the disks the block
drivers serve and writes a whole NONOS disk to the one named, then reads every sector back and
prints a receipt. The disk layout, the block client and the confirmation word come from the same
crates the desktop installer uses (`nonos_disk`, `nonos_blk_client`), so the two agree about a
disk. It is a std program (`CAPSULE_BUILD_STD := std,panic_abort`) and reads its arguments and
its confirmation like any command-line tool. The page is
[`docs/install/install-to-disk.md`](../../docs/install/install-to-disk.md).

## Commands

```
install-cli                      list the disks and what each holds (also: list)
install-cli write <word>         erase the disk whose word that is and install
            --yes                skip the typed confirmation
            --reboot             restart when the read-back passes
install-cli remove <word>        remove NONOS from the disk whose word that is
            --yes                skip the typed confirmation
```

The word is the one `list` prints beside each disk: the last four characters of the disk
serial when the part reports one, the bus name otherwise. Exit codes (`src/cli/mod.rs`): 0 done
or not confirmed, 1 usage, 2 no such disk or no working driver (also `list` with no disk
served), 3 the image, the entropy, the plan or the write failed, or the removal was refused or
failed, 4 the read-back failed.

## What `write` does

`src/cli/write.rs`, in order:

1. Finds the disk by its word among those `nonos_blk_client::survey` returns. The survey leaves
   off the disk the machine booted from, and lists one it cannot tell from it as not offered.
   A disk with 4096-byte blocks is refused (`Disk::refusal`).
2. Loads the running image from the kernel with `mk_install_source`: the bootloader, the
   kernel, the boot trailer, the boot-root record and the kernel approval when there is one
   (`src/cli/source.rs`). Without the trailer or the boot-root record it stops, since a disk
   without them would not boot. The loader configuration is the fixed
   `timeout=0\ndefault=nonos\n`.
3. Gathers what this boot carries into the store of the new disk through `std::fs`, which on NONOS
   is the vfs (`src/cli/carry.rs`).
4. Takes entropy for the disk identifiers from `crypto_random` and plans the whole disk with
   `nonos_disk::plan_install`, which asks the tools gate: on a pass the plan adds the toolchains
   partition, on a refusal the disk is planned without it and the reason is printed. A disk too
   small is refused here, before anything is typed.
5. Prints the disk and every region the plan erases and writes, then asks for the word typed
   back (`src/cli/confirm.rs`). `--yes` skips the prompt.
6. Writes the plan in 4 MiB steps and reads it all back, printing a line every ten percent
   (`src/cli/run.rs`), through `nonos_disk::Install`. It checks the disk under it before every
   write, so a disk swapped after the confirm takes no more bytes. It asks the tools gate again
   before the copy: on a pass it copies the toolchains and reads them back before the store and
   the table, on a refusal it drops the partition and goes on. A read-back mismatch names the
   region it fell in; a stop says whether anything was written (`src/cli/stopped.rs`).
7. Prints the receipt: bytes written and verified, the disk and partition GUIDs, where each
   partition lies, the store file count, the FAT32 geometry and whether the toolchains were
   copied (`src/cli/receipt.rs`).
   `--reboot` then asks capsule_power `power` service for the wiped restart
   (`power_restart`, `src/cli/receipt.rs`); only a refusal comes back.

## What `remove` does

`src/cli/remove.rs`, in order:

1. Finds the disk by its word as `write` does (`src/cli/pick.rs`).
2. Reads its table with `nonos_disk::removal` and refuses, writing nothing, unless the table holds
   the four NONOS partitions and nothing else: a disk with another system on it is never touched.
3. Prints what it clears and what it keeps, and takes the word typed back unless `--yes`.
4. Clears the head of the ESP, the store header, the plan and key header, the header ring of the
   data volume, the backup table and the primary table, in that order, then flushes
   (`nonos_disk::remove`). Cut short, it can be run again.

It is not a secure wipe: every other sector stays as it was. The firmware boot entry the loader
added for NONOS stays in the firmware settings; firmware passes over it to the next entry.

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x04008059`:

- `0x1` CoreExec, `0x8` IPC, `0x10` Memory.
- `0x40` FileSystem: what it carries comes through vfs.
- `0x8000` DeviceEnum: `MkInstallSource`, the read of the running image, is gated on it.
- `0x4000000` StoreWrite: raw sectors answer only the kernel and a StoreWrite holder.

`CAPSULE_OPTIONAL_CAPS := 0x100`: Debug, installed only on a `capsule-serial-debug` build. It
holds no graphics bit: it draws nothing. The kernel grants it `CLI_CAPS`
(`src/userspace/capsule_install/spawn.rs`), the desktop installer set less its two display
bits.

Service `service:4934:tool.install`, reply `reply:4935:endpoint.tool.install.reply`.

## Build and registration

`make nonos-mk-install-cli` builds the ELF; `make nonos-mk-install-cli-sign` makes the
certificate, manifest and trailer. The kernel embeds them under the feature
`nonos-capsule-install-cli` and registers the program by hand in
`src/userspace/tool_capsules/apps.rs` as `tool.install`, rather than through
`userland/apps.list`, since it is not a crates.io tool.

## Not done yet

- Nothing in the tree runs `tool.install` at this commit. The terminal `install` builtin goes
  to the market installer (`userland/capsule_terminal/src/jobs/classify.rs`), and no other
  capsule names the service.
- The one host test covers what a stop says (`src/cli/stopped.rs`). The layout, the plan and the
  install it drives are `nonos_disk`.
