# ADR 0024, layout: the tools partition of an installed disk

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.
Unit T6b of the [plan](0024-toolchains-in-a-verified-region-plan.md),
built and tested on the host. Both installers lay it out with the
[copy](0024-toolchains-in-a-verified-region-copy.md)
([install](0024-toolchains-in-a-verified-region-install.md)).

## Where it sits

```text
  262144 .. E      NONOS-DATA    the data volume, smaller by the region
  E .. T           NONOS-TOOLS   the region ceiling, 6 GiB, whole MiBs
  T .. end - 33    NONOS-ESP     where it sits on a disk without tools
```

`Plan::with_tools` lays it out; `Plan::new` does not, and writes the disk
it wrote before, table and identifiers included. A 6 GiB region on every
disk would raise the smallest disk from 2.3 GB to 8.7 GB for an image
with no toolchain, so the partition is there only when a stick lists a
bundle. A disk too small for it is refused before any write.

The packer and the installer read one ceiling,
`userland/nonos_toolchain_bundle/src/ceiling.rs`.

## The table

The entries go in disk order, so the ESP is the fifth entry on a disk
with tools and the fourth without. Firmware, the loader and the kernel
find a partition by its type or its unique GUID, never by its entry: the
boot entry of the loader carries the device path firmware built. The tools
entry has the `NONOS-TOOLS` type, the name `NONOS-TOOLS` and no Block IO,
like the store, plan and data. Its unique GUID takes entropy bytes past
the ones the other identifiers took before, so those are unchanged; on a
disk without tools it is zero, as its table reads back.

## Install, update and removal

| Path | The tools partition |
|---|---|
| install | the list zeroed after the ESP, then the copy before the store and the table, and the list it wrote read back |
| update | kept as the table places it: from the end of the data partition to the ESP, whole MiBs, no more than the ceiling, the data partition no smaller than its least; the region rewritten or the list cleared before the ESP ([update](0024-toolchains-in-a-verified-region-update.md)); never added |
| removal | the list zeroed before the tables, only when the entry is where an update would keep it |

An update of a disk from a smaller ceiling keeps its partition: a region
that no longer fits clears the list, and growing it is a new install.

## The kernel

The kernel code is unchanged. Its GPT reader, built for the host, finds
the installed partition by the type the installer writes, where the layout
put it, and the data partition ending at it
(`userland/nonos_disk/tests/the_kernel_gpt/the_kernel_finds_the_tools_partition_the_installer_writes.rs`).

## Conditions on T6c

- A copy that fails ends the install before the table is written.
- The installers lay the partition out only with the copy and the kernel
  check, and refuse the kept disk as a target.
- Until T6d, an update says that it leaves the toolchains as they are.
  Met by T6d, which rewrites them or clears their list.

## Open, for the kernel owner

- The kernel takes the one tools entry wherever a table puts it. A table
  written by a holder of the block driver service, which reaches the GPT
  sectors too, can move it over the data partition: the write refusal
  then refuses the kernel writes there. What is served stays checked by
  the chunk hashes, so the cost is availability. Whether the kernel holds
  the tools entry to the place this page gives it, and refuses writes to
  the GPT sectors, is a kernel decision.
