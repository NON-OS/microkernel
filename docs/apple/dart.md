# The DART of the M5: confining a device DMA

This page is for someone changing how NØNOS confines DMA on the MacBook
Air M5. Each DMA master there sits behind its own DART, an IOMMU of
Apple: 29 nodes `dart,t8110` in the M5 device tree
([m5-map.md](m5-map.md), A-DART). The driver is in
`src/arch/aarch64/iommu/dart/`, from the layout of Linux driver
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
flowchart LR
    dev[DMA master] -->|stream id, device address| dart[DART unit]
    dart -->|TTBR: root| root[root table]
    root -->|table entry| leaf[leaf table]
    leaf -->|page entry| ram[physical page]
    space[table.rs: Space] -->|map, unmap| root
    unit[unit.rs: Dart] -->|attach: TTBR then TCR| dart
    unit -->|flush, retire| dart
```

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
root and keeps the physical address private.

A t8110 reads the tables coherently, by the driver rule rather than a
device-tree property: the ADT carries no `dma-coherent`, so the stage writes
none and the kernel reads none. Linux Apple DART driver sets
`coherent_walk` for every DART it drives (AsahiLinux/linux at 201be96,
`drivers/iommu/apple-dart.c` line 804), and its `io-pgtable-dart.c`
(line 414) refuses a non-coherent walk; m1n1 (`src/dart.c` at 1c6e5d8)
writes its tables with a store barrier alone. Table stores therefore take a
`dsb st` before each TLB command and before the TTBR write, and no cache
maintenance. Any DART that is not `dart,t8110` is refused.

## One unit

`Dart::reset` reads the geometry, then the PROTECT register. If firmware
locked the TTBRs and TCRs (bit 0), it refuses and writes nothing.
Otherwise, as Linux does, it:

1. writes every stream TCR and TTBR to 0;
2. enables every stream word;
3. clears and unmasks errors;
4. flushes every stream.

```mermaid
sequenceDiagram
    participant K as Kernel
    participant D as DART
    K->>D: store barrier (dsb st)
    K->>D: TTBR(sid) = valid | root >> 14 << 2
    K->>D: TCR(sid) = translate | four-level when wide
    K->>D: store barrier
    K->>D: TLB_CMD = flush sid
    D-->>K: TLB_CMD busy bit clears
```

A stream is either translated or off; none is ever in bypass. `detach`
writes its TCR and TTBR to 0 and flushes it. A flush waits on the busy bit
for at most 100,000 reads (`FLUSH_READS`), then reports `FlushStuck`. Linux
allows 100 µs, polling each microsecond, and a register read is shorter.

`retire(stale)` is the only way an unmapped page comes back. It flushes
every stream the unit attached to the space of the token, then returns the
physical address. A flush that sticks returns the token instead, and the
page stays out of use. A stream detached since was flushed by its detach.

## From the ADT

The first stage reads each `dart,t8110` node under `/arm-io`
(`nonos-apple-stage1/src/adt_dart.rs`) and writes the DARTs it keeps into
the tree of the kernel. Every DART on the M5 has three to eight register
windows, named by its `instance` property: 16 bytes a window, a fourcc
stored byte-reversed, an index and an 8-byte name. Beside the DART window
are power-state windows (`PSWR`) and on some a DMA address filter
(`DAPF`) or an `SMMU` window. The stage uses the DART windows: a node
with several (`dart-usb0` and `-usb1`, `dart-ave`, `dart-isp`,
`dart-ane`) has each described as a DART of its own, 36 instances on the
M5, but none of its mappers is taken until a device class says which
instance a stream is on. A node of several windows and no `instance` is
left out. A window whose end runs past the address space refuses every
DART, as the finder of the kernel refuses it. An `instance` not 16 bytes a window, or naming no DART window,
refuses every DART.

### DARTs of several DART windows (row A-9a)

USB-C needs `dart-usb0` and `dart-usb1`. On the M5 each has four windows:
`DART` 0 (named `LLT`) at +0x0 and `DART` 1 (named `BLK`) at +0x80000,
each 0xc000 long, then two `PSWR`. Its one mapper, `mapper-usb0`, is
stream 1, and the node `sid` is `<1, 14>`. The two sources agree on the
second window and differ on the first:

- m1n1 (`src/usb.c` at 1c6e5d8, `usb_dart_init`) programs window 1 alone,
  with the stream of the mapper;
- The t8112 tree of Asahi Linux (at 201be96) gives the controller both,
  `iommus = <&dwc3_0_dart_0 0>, <&dwc3_0_dart_1 1>`: stream 0 on the
  first instance, stream 1 on the second.

The plan, in its own commits:

1. The stage describes each DART window of such a node as its own DART
   in the tree of the kernel, with its own phandle. Done.
2. A device behind one names every instance it uses in `iommus`, as
   The tree of Asahi does. The kernel `iommus` reader takes several units
   (today it refuses them), and the broker attaches every stream on every
   unit or none, refusing the claim if any unit is not in service.
3. Which instances and streams a device uses is taken per device class,
   from a source; for USB, Asahi binding above, checked on the M5.

Until then a device behind such a DART gets no DMA (below).

## Domains

`DartSet` (`set.rs`, `set_domains.rs`, `set_map.rs`) is what the kernel
IOMMU contract drives. A DART is probed at boot without a write, and a
firmware-locked one is refused. It is reset, every stream off, only when its
first device attaches, so a DART firmware still uses keeps its streams
until then.

A domain takes the walk of the first DART a device of it attaches to and
serves that DART alone; a device behind another DART is refused, and a
stream another domain holds is refused. A map before that first attach has
no tables to go in and is refused. Maps are whole 16 KiB pages, device
address, physical address and length alike: a smaller grant would hand the
device the rest of the page around it. A map is all or none, and one whose
rollback cannot be flushed is `Stranded`. An unmap returns only once every
stream on the space is flushed. Freeing a domain turns its streams off
before its tables go; a stream that will not go off keeps both. A stream
whose attach flush stuck is that of the domain, so it goes off with the domain.

The set stands behind `memory::iommu` (`backend/`). On aarch64 the backend
is the SMMUv3 when the SMMU of the tree comes into service, else the DARTs when
any does; the choice is made once, at bring-up, before any domain exists.
Tables are 16 KiB runs taken from the frame allocator, aligned, zeroed and
scrubbed when they go back. The broker names a DART device by the DART
phandle and its stream (`DeviceAddress::Dart`), since each DART numbers its
streams from zero, and refuses a device whose DART is not in service. The
capabilities say 16 KiB pages and the reach of the narrowest DART.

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
