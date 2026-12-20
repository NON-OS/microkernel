# The DART of the M5: confining a device DMA

This page is for someone changing how NØNOS confines DMA on the MacBook
Air M5. Each DMA master there sits behind its own DART, an IOMMU of
Apple: 29 nodes `dart,t8110` in the M5 device tree
([m5-map.md](m5-map.md), A-DART). The driver is in
`src/arch/aarch64/iommu/dart/`, from the layout of the Linux driver
(`drivers/iommu/apple-dart.c` and `drivers/iommu/io-pgtable-dart.c`,
torvalds/linux master). Its host tests and fuzz targets are in
`userland/apple_proofs/`.

## The parts

| File | What it does |
|---|---|
| `regs.rs` | The registers, as a type only this file can make |
| `geometry.rs` | Widths, stream count and table levels, from PARAMS3 and PARAMS4 |
| `pte.rs` | Page and table entries |
| `table.rs`, `table_types.rs` | One address space: map, unmap, walk |
| `unit.rs`, `unit_types.rs`, `unit_fault.rs` | One DART: reset, attach, detach, flush, retire, faults |
| `window.rs` | The registers over a device-memory mapping |

All but `window.rs` only compute.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    dev[DMA master] -->|stream id, device address| dart[DART unit]
    dart -->|TTBR: root| root[root table]
    root -->|table entry| leaf[leaf table]
    leaf -->|page entry| ram[physical page]
    space[table.rs: Space] -->|map, unmap| root
    unit[unit.rs: Dart] -->|attach: TTBR then TCR| dart
    unit -->|flush, retire| dart
```

## What is shown, and what is not

| Property | Shown by |
|---|---|
| Every register the driver can name is aligned and inside the 0x1800-byte window | `dart_tests.rs` |
| Geometry and entries as Linux reads and writes them; refusals | `dart_tests.rs`; fuzz target `dart_entries` |
| The tables say exactly what was mapped, never alias, never lose a mapping | `dart_table_tests.rs`; fuzz target `dart_table` |
| Reset, TTBR before TCR, a barrier before each TLB command, retire flushes every stream on the space | `dart_unit_tests.rs`; fuzz target `dart_unit` |
| A domain serves one DART and a stream one domain; maps whole pages, all or none; no stream on a freed root; tables freed once, never touched after | `dart_set_tests.rs`; fuzz target `dart_set` |

Fuzz runs on the build host with `cargo fuzz run <target> --
-max_total_time=60` in `userland/apple_proofs/fuzz`, at the commit that
last changed each target: `dart_entries` 15.2 million inputs, `dart_table`
0.96 million and `dart_unit` 3.1 million, none failing. `dart_set` ran 0.28
million inputs, none failing, after the stuck-attach case it found was
fixed (`set_domains.rs`).

Not yet shown:

- the driver on the M5;
- PARAMS1 and PARAMS2, which the driver does not read: the page size is
  required to be 16 KiB, which the device map records, and bypass is never
  used;
- grants smaller than 16 KiB: the broker places grants on 4 KiB pages, and
  the set refuses them.
- DARTs of several DART windows. A device behind one gets no DMA: the
  stage writes no such DART, so the broker finds no IOMMU in service for
  its `iommus` and refuses it (`stream_confine_proofs`,
  `dart_left_out_tests.rs`). USB-C (row A-9) needs `dart-usb0` and
  `dart-usb1`, each two DART windows, so that row waits on them.

ANS has no DART: its DMA is bounded by a SART (`sart,coastguard`), whose
layout is not sourced (release row A-SART). ANS DMA stays off until it is.

## Parts

- [Geometry, entries and one address space](dart-tables.md)
- [One unit, units read from the ADT, and domains](dart-units.md)
