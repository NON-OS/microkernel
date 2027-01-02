# The DART of the M5: confining a device DMA

This page is for someone changing how NØNOS confines DMA on the MacBook
Air M5. Each DMA master there sits behind its own DART, an IOMMU of
Apple: 29 nodes `dart,t8110` in the M5 device tree
([m5-map.md](m5-map.md), A-DART). The driver is in
[`src/arch/aarch64/iommu/dart/mod.rs:17`](../../src/arch/aarch64/iommu/dart/mod.rs#L17 "DART"), from the layout of the Linux driver
(`drivers/iommu/apple-dart.c` and `drivers/iommu/io-pgtable-dart.c`,
torvalds/linux master). Every stream translates and none is put in
bypass ([`mod.rs:20`](../../src/arch/aarch64/iommu/dart/mod.rs#L20 "translates")). Its host tests and fuzz targets are in
`userland/apple_proofs/` ([`dart_tests.rs:17`](../../userland/apple_proofs/src/dart_tests.rs#L17 "params_give_the_tables_linux_would_build")).

## The parts

| File | What it does |
|---|---|
| [`regs.rs:26`](../../src/arch/aarch64/iommu/dart/regs.rs#L26 "Reg") | The registers, as a type only this file can make |
| [`geometry.rs:51`](../../src/arch/aarch64/iommu/dart/geometry.rs#L51 "from_params") | Widths, stream count and table levels, from PARAMS3 and PARAMS4 |
| [`pte.rs:51`](../../src/arch/aarch64/iommu/dart/pte.rs#L51 "page") | Page and table entries |
| [`table.rs:34`](../../src/arch/aarch64/iommu/dart/table.rs#L34 "Space"), `table_types.rs` | One address space: map, unmap, walk |
| [`unit.rs:40`](../../src/arch/aarch64/iommu/dart/unit.rs#L40 "reset"), `unit_types.rs`, `unit_fault.rs` | One DART: reset, attach, detach, flush, retire, faults |
| [`left.rs:50`](../../src/arch/aarch64/iommu/dart/left.rs#L50 "read"), [`was.rs:25`](../../src/arch/aarch64/iommu/dart/was.rs#L25 "Was") | What firmware left the streams doing |
| [`window.rs:41`](../../src/arch/aarch64/iommu/dart/window.rs#L41 "new") | The registers over a device-memory mapping |

All but `window.rs` only compute.

Before the first reset of a DART, [`Left::read`](../../src/arch/aarch64/iommu/dart/left.rs#L50 "read") reads the PROTECT
register and the TCR and TTBR of every stream, and writes nothing. The raw words
go to the kernel log alone ([`backend/left.rs:24`](../../src/arch/aarch64/iommu/dart/backend/left.rs#L24 "say")), since a TTBR names physical
memory. [`was_left`](../../src/arch/aarch64/iommu/dart/backend/query.rs#L71 "was_left") answers for one stream in words: was off, was
translating, was bypass, or locked. No mapping of firmware is kept.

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
| Every register the driver can name is aligned and inside the 0x1800-byte window ([`regs.rs:62`](../../src/arch/aarch64/iommu/dart/regs.rs#L62 "WINDOW_LEN")) | [`dart_tests.rs:66`](../../userland/apple_proofs/src/dart_tests.rs#L66 "every_register_the_driver_can_name_lies_aligned_inside_the_window") |
| Geometry and entries as Linux reads and writes them; refusals | [`dart_tests.rs:48`](../../userland/apple_proofs/src/dart_tests.rs#L48 "a_page_entry_holds_its_address_and_access"); fuzz target [`dart_entries`](../../userland/apple_proofs/fuzz/fuzz_targets/dart_entries.rs#L30 "fuzz_target") |
| The tables say exactly what was mapped, never alias, never lose a mapping | [`dart_table_tests.rs:51`](../../userland/apple_proofs/src/dart_table_tests.rs#L51 "a_page_maps_translates_and_unmaps"); fuzz target [`dart_table`](../../userland/apple_proofs/fuzz/fuzz_targets/dart_table.rs#L59 "fuzz_target") |
| Reset, TTBR before TCR, a barrier before each TLB command, retire flushes every stream on the space | [`dart_unit_tests.rs:47`](../../userland/apple_proofs/src/dart_unit_tests.rs#L47 "attach_orders_the_tables_then_the_ttbr_then_the_tcr_then_the_flush"); fuzz target [`dart_unit`](../../userland/apple_proofs/fuzz/fuzz_targets/dart_unit.rs#L40 "fuzz_target") |
| A stream is in one domain, whose DARTs walk one set of tables; maps whole pages, all or none; no stream on a freed root; tables freed once, never touched after | [`dart_set_tests.rs:46`](../../userland/apple_proofs/src/dart_set_tests.rs#L46 "a_dart_is_reset_for_its_first_device_only_and_a_stream_is_one_domains"); fuzz target [`userland/apple_proofs/fuzz/fuzz_targets/dart_set.rs:25`](../../userland/apple_proofs/fuzz/fuzz_targets/dart_set.rs#L25 "fuzz_target") |
| A device address past 40 bits, as the `vm-base` 0x10000004000 is, needs PARAMS3 to say at least 41 bits; three table levels reach it | [`dart_wide_tests.rs:18`](../../userland/apple_proofs/src/dart_wide_tests.rs#L18 "a_device_address_of_forty_one_bits_is_reached_by_a_dart_that_wide"), [`dma_wide_tests.rs:43`](../../userland/apple_proofs/src/dma_wide_tests.rs#L43 "bytes_lent_from_a_forty_one_bit_window_are_read_there_and_come_back") |
| [`address_width`](../../src/arch/aarch64/iommu/dart/backend/query.rs#L65 "address_width") gives the width of one DART, which a narrower one beside it does not lower; `capabilities` gives the narrowest | [`dart_wide_tests.rs:43`](../../userland/apple_proofs/src/dart_wide_tests.rs#L43 "a_narrow_dart_beside_it_takes_no_bit_from_a_wide_one") |

Fuzz runs on the build host with `cargo fuzz run <target> --
-max_total_time=60` in `userland/apple_proofs/fuzz`, at the commit that
last changed each target: `dart_entries` 15.2 million inputs, `dart_table`
0.96 million and `dart_unit` 2.4 million, none failing. `dart_set` ran 0.19
million inputs, none failing, after the stuck-attach case it found was
fixed ([`set_domains.rs:41`](../../src/arch/aarch64/iommu/dart/set_domains.rs#L41 "attach"), [test](../../userland/apple_proofs/src/dart_set_tests.rs#L137 "a_stream_whose_attach_flush_stuck_is_off_at_once_and_its_tables_wait")).

The broker rounds and aligns each grant to the 16 KiB leaf of a DART
([`grant_unit`](../../src/hardware/broker/dma/unit_rule.rs#L31 "grant_unit")); the set refuses a smaller map ([`dart_set_tests.rs:175`](../../userland/apple_proofs/src/dart_set_tests.rs#L175 "a_4k_grant_is_refused_and_leaves_nothing_mapped")).

Not yet shown:

- the driver on the M5;
- PARAMS1 and PARAMS2, which the driver does not read: the page size is
  required to be 16 KiB ([`PAGE_SHIFT`](../../src/arch/aarch64/iommu/dart/geometry.rs#L23 "PAGE_SHIFT")), which the device map records, and bypass
  is never used.
- DARTs of several DART windows. The stage describes each window as a
  DART of its own but takes none of its mappers, since the ADT does not
  say which instance a mapper stream is on, so a device behind one gets
  no `iommus` and is left out ([`adt_dart.rs:37`](../../nonos-apple-stage1/src/adt_dart.rs#L37 "DART"),
  [`kernel_tree_dart.rs:25`](../../nonos-apple-stage1/src/kernel_tree_dart.rs#L25 "iommu")). A device that names a DART not in
  service is refused by the broker
  ([`dart_left_out_tests.rs:17`](../../userland/stream_confine_proofs/src/dart_left_out_tests.rs#L17 "a_device_behind_a_left_out_dart_is_refused_dma_never_unconfined")). USB-C (row A-9) needs `dart-usb0` and
  `dart-usb1`, each two DART windows
  ([test](../../userland/apple_stage1_proofs/src/tests/adt_dart_instance_tests.rs#L40 "several_dart_windows_are_each_described_and_no_mapper_taken")), so that row waits on them.

ANS has no DART: its DMA is bounded by a SART (`sart,coastguard`), whose
layout is not sourced (release row A-SART, [sart.md](sart.md)). ANS DMA stays
off until it is.

Some DARTs of the M5 carry a property `pt-region-N`, the 16 bytes of a
physical range that m1n1 takes page-table memory from (`dart_setup_pt_region`,
src/dart.c, AsahiLinux/m1n1 at e7183b6). In the device tree read under macOS
on the M5 those are the DARTs of AOP, PMP, DCP, the two external DCPs and the
three displays. `dart-mtp`, `dart-sio` and the USB and PCIe DARTs have none,
so the driver reads no such property.

## Parts

- [Geometry, entries and one address space](dart-tables.md)
- [One unit, units read from the ADT, and domains](dart-units.md)
