# Install to disk: what is written

The partitions the installer lays out, what each one holds, what it leaves
on the disk, and what an update writes instead.

## What is written

The disk gets a GPT with four partitions, laid out in 512-byte sectors
([places.rs](../../userland/nonos_disk_map/src/places.rs#L40 "STORE_BASE_LBA"), [PLAN_LBA](../../userland/nonos_disk_map/src/places.rs#L51 "PLAN_LBA"), [DATA_FLOOR](../../userland/nonos_disk_map/src/places.rs#L62 "DATA_FLOOR"), [`userland/nonos_disk/src/layout/plan.rs:44`](../../userland/nonos_disk/src/layout/plan.rs#L44 "esp_sectors_for")),
and a fifth, `NONOS-TOOLS`, when the stick carries toolchains and the
kernel allows the copy (below):

| Sectors | Partition | What it holds |
|---|---|---|
| 0 to 33 | | the protective MBR and the primary GPT |
| 256 to 245,759 | `NONOS-STORE` | the package store |
| 245,760 to 262,143 | `NONOS-PLAN` | the [disk plan](../overview/glossary-claim-epoch.md#disk-plan) naming the data volume, then the key header, cleared |
| 262,144 to the ESP | `NONOS-DATA` | the data volume, everything between the plan and the ESP |
| 1 GiB, or whole MiBs more for larger boot files, ending on the last MiB boundary before the backup GPT | `NONOS-ESP` | the boot files |
| the last 33 sectors | | the backup GPT |

The [ESP](../overview/glossary-dma-pool.md#esp) holds `EFI/BOOT/BOOTX64.EFI`, then `kernel.bin`, `bootloader.trailer`, `boot_root.approval`, `boot.cfg` and, when the running image has one, `kernel.approval` under `EFI/nonos/`, and `startup.nsh` at the top ([`userland/nonos_disk/src/image/nonos.rs:60`](../../userland/nonos_disk/src/image/nonos.rs#L60 "tree")). The loader and kernel bytes are the ones the loader verified on this boot and handed to the kernel, read back from the kernel and not read again from the stick ([`userland/capsule_install/src/install/source/load.rs:112`](../../userland/capsule_install/src/install/source/load.rs#L112 "mk_install_source")).

The store carries, in this order, while it has room: the answers of setup and their marker, the wallpapers those answers keep, the files the Linux programs read, then the signed programs under `/linux/` and then `/capsules/`, each program whole or not at all ([`userland/nonos_disk/src/carry/gather.rs:38`](../../userland/nonos_disk/src/carry/gather.rs#L38 "gather")). Nothing else from the running session is carried: files you made, the consent to run installed software and remembered Wi-Fi networks stay behind. The store is not encrypted: the kernel writes it to the disk as it is given ([`src/syscall/microkernel/store_write.rs:74`](../../src/syscall/microkernel/store_write.rs#L74 "write_store")).

The data volume is the encrypted part. The installer clears its key header and zeroes its header ring ([`userland/nonos_disk/src/session/queue_state.rs:35`](../../userland/nonos_disk/src/session/queue_state.rs#L35 "state_jobs")), so the first boot from the disk keys the volume with the TPM and formats it.

The installer is not a secure wipe. It first wipes the old partition tables and the kernel markers, then writes the ESP, the zeroed header ring and key header, the toolchains when they are copied, the store, the disk plan and the new tables, in that order ([`userland/nonos_disk/src/session/queue.rs:60`](../../userland/nonos_disk/src/session/queue.rs#L60 "queue")).

The toolchains go into `NONOS-TOOLS`, between the data volume and the ESP, only when the kernel says, at the plan and again just before the copy, that this boot may copy them to this disk. Each is read back as it is written. On any refusal the disk is laid out without them and the install goes on; a copy that fails ends the install before the new tables. The receipt says which. [ADR 0024](../../adr/0024-toolchains-in-a-verified-region-install.md) has the checks. The rest of the data region is not overwritten: what the disk held there stays on it until the new volume writes over it. NONOS never reads those old bytes, but they are not destroyed.

### What an update writes

An update, `Update NØNOS (keep my data)` on the Confirm screen, writes less. It lays the same ESP over the `NONOS-ESP` the disk already has, and the new store over `NONOS-STORE`, and writes nothing to sectors 0 to 33, `NONOS-PLAN`, `NONOS-DATA` or the backup GPT: the table, its GUIDs, the disk plan, the key header and the data volume stay as they are. It first clears the first sectors of the ESP and the header of the store, then writes the tables, directories and files of the ESP, then the store with its header last, and the first sectors of the ESP last of all, so no firmware finds a volume to boot there until the update is whole ([`userland/nonos_disk/src/session/queue_keep.rs:48`](../../userland/nonos_disk/src/session/queue_keep.rs#L48 "keep_queue")). Its store carries what that of an install does, but the answers of setup come from the store of the disk itself when they are there and check ([source.rs](../../userland/nonos_disk/src/keep/source.rs#L39 "DiskAnswers")). Nothing else the old store held carries over, and neither the bytes of the old store nor those of the old ESP past what the update writes are destroyed. [Update](update.md) has the steps.

The installer offers an update only on a disk whose table, extents and plan are the ones above ([`userland/nonos_disk/src/keep/table.rs:53`](../../userland/nonos_disk/src/keep/table.rs#L53 "read_table")), and whose key header says a new release opens the data volume: a passphrase, or a TPM key wrapped under the release-approved chain with the handover the installed system leaves when it is prepared ([key.rs](../../userland/nonos_disk/src/keep/key.rs#L52 "key_state")). The new release ESP files must fit the `NONOS-ESP` there ([fit.rs](../../userland/nonos_disk/src/keep/fit.rs#L32 "for_image")).

## See also

- [Install to disk](install-to-disk.md)
- [Update](update.md)
- [Where this comes from](install-to-disk-sources.md)
