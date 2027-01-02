# The M5 DART: geometry, entries and one address space

This page covers the page-table geometry of the t8110 DART and how one
address space is built.

## Geometry and entries

PARAMS3 gives the physical width in bits 29:24 and the device address width
in 21:16; PARAMS4 gives the stream count in 8:0
([`geometry.rs:52-54`](../../src/arch/aarch64/iommu/dart/geometry.rs#L52-L54 "oas")). `from_params` refuses
([`geometry.rs:51`](../../src/arch/aarch64/iommu/dart/geometry.rs#L51 "from_params")):

- a physical width other than 36 or 42;
- a device width wider than the physical one, or no wider than one page;
- no streams, or more than 256.

Pages are 16 KiB, and a table is 2048 eight-byte entries
([`geometry.rs:23-27`](../../src/arch/aarch64/iommu/dart/geometry.rs#L23-L27 "PAGE_SHIFT")). A walk reads two
levels for a 36-bit device address and three past it
([`geometry.rs:64`](../../src/arch/aarch64/iommu/dart/geometry.rs#L64 "levels")). The TCR four-level bit is set past 36 bits, as
Linux sets it ([`four_level`](../../src/arch/aarch64/iommu/dart/geometry.rs#L70 "four_level")).

| Entry bits | Meaning |
|---|---|
| 0 | valid ([`pte.rs:25`](../../src/arch/aarch64/iommu/dart/pte.rs#L25 "VALID")) |
| 1, 2, 3 | no cache, no write, no read ([`pte.rs:26-28`](../../src/arch/aarch64/iommu/dart/pte.rs#L26-L28 "NO_CACHE")) |
| 37:10 | the physical address bits 41:14 ([`pte.rs:29`](../../src/arch/aarch64/iommu/dart/pte.rs#L29 "PADDR")) |
| 51:40, 63:52 | the sub-page window, 0 to 0xfff: the whole page ([`pte.rs:31`](../../src/arch/aarch64/iommu/dart/pte.rs#L31 "SUBPAGE_END")) |

A table entry carries its table address the same way and nothing else
([`pte.rs:70`](../../src/arch/aarch64/iommu/dart/pte.rs#L70 "table")). [`page`](../../src/arch/aarch64/iommu/dart/pte.rs#L51 "page") refuses an address off a 16 KiB page or past bit 41, and an access
of neither read nor write.

## One address space

[`Space::map`](../../src/arch/aarch64/iommu/dart/table.rs#L75 "map") refuses:

- a device or physical address off a page;
- a device address past what the tables reach;
- a page already mapped;
- running out of tables.

A refused mapping writes nothing, and a mapping that runs out of tables part
way leaves every earlier one as it was
([`dart_table_tests.rs:100`](../../userland/apple_proofs/src/dart_table_tests.rs#L100 "running_out_of_tables_part_way_keeps_what_was_mapped")). [`translate`](../../src/arch/aarch64/iommu/dart/table.rs#L106 "translate") answers for an address
past the reach with nothing, never with an alias of a lower address.

[`unmap`](../../src/arch/aarch64/iommu/dart/table.rs#L93 "unmap") returns a [`Stale`](../../src/arch/aarch64/iommu/dart/table_types.rs#L47 "Stale") token, not the page. The token carries the space
root and keeps the physical address out of the hands of the caller.

A t8110 reads the tables coherently, by the driver rule rather than a
device-tree property: the ADT carries no `dma-coherent`, so the stage writes
none and the kernel reads none
([`kernel_tree_dart.rs:20`](../../nonos-apple-stage1/src/kernel_tree_dart.rs#L20 "coherent"), [`info.rs:19`](../../src/arch/fdt/find/dart/info.rs#L19 "coherent")). The Linux Apple DART driver sets
`coherent_walk` for every DART it drives (AsahiLinux/linux at 201be96,
`drivers/iommu/apple-dart.c` line 804), and its `io-pgtable-dart.c`
(line 414) refuses a non-coherent walk; m1n1 (its `dart.c` at 1c6e5d8)
writes its tables with a store barrier alone. Table stores therefore take a
`dsb st` ([`window.rs:62`](../../src/arch/aarch64/iommu/dart/window.rs#L62 "dsb")) before each TLB command and before the TTBR write
([`unit.rs:68`](../../src/arch/aarch64/iommu/dart/unit.rs#L68 "barrier"), [`unit.rs:89`](../../src/arch/aarch64/iommu/dart/unit.rs#L89 "barrier")), and no cache maintenance. Any
DART that is not `dart,t8110` is refused ([`adt_dart.rs:75`](../../nonos-apple-stage1/src/adt_dart.rs#L75 "is_compatible"),
[`find.rs:29`](../../src/arch/fdt/find/dart/find.rs#L29 "T8110")).
