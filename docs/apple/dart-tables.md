# The M5 DART: geometry, entries and one address space

This page covers the page-table geometry of the t8110 DART and how one
address space is built.

## Geometry and entries

PARAMS3 gives the physical width in bits 29:24 and the device address width
in 21:16; PARAMS4 gives the stream count in 8:0. `from_params` refuses:

- a physical width other than 36 or 42;
- a device width wider than the physical one, or no wider than one page;
- no streams, or more than 256.

Pages are 16 KiB, and a table is 2048 eight-byte entries. A walk reads two
levels for a 36-bit device address and three past it. The TCR
four-level bit is set past 36 bits, as Linux sets it.

| Entry bits | Meaning |
|---|---|
| 0 | valid |
| 1, 2, 3 | no cache, no write, no read |
| 37:10 | the physical address bits 41:14 |
| 51:40, 63:52 | the sub-page window, 0 to 0xfff: the whole page |

A table entry carries its table address the same way and nothing else.
`page` refuses an address off a 16 KiB page or past bit 41, and an access
of neither read nor write.

## One address space

`Space::map` refuses:

- a device or physical address off a page;
- a device address past what the tables reach;
- a page already mapped;
- running out of tables.

A refused mapping writes nothing, and a mapping that runs out of tables part
way leaves every earlier one as it was. `translate` answers for an address
past the reach with nothing, never with an alias of a lower address.

`unmap` returns a `Stale` token, not the page. The token carries the space
root and keeps the physical address out of the hands of the caller.

A t8110 reads the tables coherently, by the driver rule rather than a
device-tree property: the ADT carries no `dma-coherent`, so the stage writes
none and the kernel reads none. The Linux Apple DART driver sets
`coherent_walk` for every DART it drives (AsahiLinux/linux at 201be96,
`drivers/iommu/apple-dart.c` line 804), and its `io-pgtable-dart.c`
(line 414) refuses a non-coherent walk; m1n1 (its `dart.c` at 1c6e5d8)
writes its tables with a store barrier alone. Table stores therefore take a
`dsb st` before each TLB command and before the TTBR write, and no cache
maintenance. Any DART that is not `dart,t8110` is refused.
