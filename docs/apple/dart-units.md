# The M5 DART: units and domains

This page covers driving one DART unit, finding the units in the ADT, and
the domains a device is confined to.

## One unit

[`Dart::reset`](../../src/arch/aarch64/iommu/dart/unit.rs#L40 "reset") reads the geometry, then the PROTECT register. If firmware
locked the TTBRs and TCRs (bit 0, [`regs.rs:51`](../../src/arch/aarch64/iommu/dart/regs.rs#L51 "PROTECT_TTBR_TCR")), it refuses and writes
nothing. Otherwise, as Linux does, it ([`unit.rs:47-58`](../../src/arch/aarch64/iommu/dart/unit.rs#L47-L58 "sid")):

1. writes every stream TCR and TTBR to 0;
2. enables every stream word;
3. clears and unmasks errors;
4. flushes every stream.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

The diagram is [`Dart::attach`](../../src/arch/aarch64/iommu/dart/unit.rs#L79 "attach") and [`flush`](../../src/arch/aarch64/iommu/dart/unit.rs#L67 "flush"). A stream is either
translated or off; none is ever in bypass. [`detach`](../../src/arch/aarch64/iommu/dart/unit.rs#L98 "detach") writes its TCR and TTBR
to 0 and flushes it. A flush waits on the busy bit for at most 100,000
reads ([`FLUSH_READS`](../../src/arch/aarch64/iommu/dart/unit_types.rs#L34 "FLUSH_READS")), then reports [`FlushStuck`](../../src/arch/aarch64/iommu/dart/unit_types.rs#L46 "FlushStuck"). Linux
allows 100 µs, polling each microsecond, and a register read is shorter.

[`src/arch/aarch64/iommu/dart/unit.rs:126`](../../src/arch/aarch64/iommu/dart/unit.rs#L126 "retire") is the only way an unmapped page comes back. It flushes
every stream the unit attached to the space of the token, then returns the
physical address. A flush that sticks returns the token instead, and the
page stays out of use. A stream detached since was flushed by its detach.

## From the ADT

The first stage reads each `dart,t8110` node under `/arm-io`
([`adt_dart.rs:75`](../../nonos-apple-stage1/src/adt_dart.rs#L75 "is_compatible")) and writes the DARTs it keeps into
the kernel tree ([`kernel_tree_dart.rs:34`](../../nonos-apple-stage1/src/kernel_tree_dart.rs#L34 "write")). Each of the 29 DARTs in the M5 dump
has three or more register windows (for one,
[`apple-m5-j813-adt.tsv:158`](../hardware/apple-m5-j813-adt.tsv#L158 "dart")), named by its `instance` property
([`dart_windows`](../../nonos-apple-stage1/src/adt_dart.rs#L168 "dart_windows")): 16 bytes a window, a fourcc
stored byte-reversed, an index and an 8-byte name. Beside the DART window
are power-state windows (`PSWR`) and on some a DMA address filter
(`DAPF`) or an `SMMU` window. The stage uses the DART windows: a node
with several (`dart-usb0` and `-usb1`, `dart-ave`, `dart-isp`,
`dart-ane`) has each described as a DART of its own, but none of its
mappers is taken until a device class says which instance a stream is on
([`adt_dart.rs:157`](../../nonos-apple-stage1/src/adt_dart.rs#L157 "mapper")). A node of several windows and no `instance` is
left out.

A node that reads wrongly is left out whole, with its devices, and the
others stay: a window whose end runs past the address space
([`adt_dart.rs:149`](../../nonos-apple-stage1/src/adt_dart.rs#L149 "checked_add")), or an `instance` not 16 bytes a window or naming no
DART window ([`adt_dart.rs:169`](../../nonos-apple-stage1/src/adt_dart.rs#L169 "inst")). The panel names the first such node and
the rule ([`survey.rs:64`](../../nonos-apple-stage1/src/survey.rs#L64 "read wrongly")). Three mappers of `dart-apcie0` name no
stream in the tree iBoot starts from (macOS 26.7.3 on the M5, read
2026-12-29), so they are left out and the DART kept
([test](../../userland/apple_stage1_proofs/src/tests/adt_dart_m5_tests.rs#L130 "the_pcie_mappers_of_an_m5_without_a_stream_cost_no_dart")). A phandle two mappers share names neither.

The kernel brings up only the DARTs a device names in `iommus`, or all where none does
([`named.rs:29`](../../src/arch/fdt/find/dart/named.rs#L29 "named")): one that is off with its device can fault when read.

### DARTs of several DART windows (row A-9a)

USB-C needs `dart-usb0` and `dart-usb1`. On the M5 each has four windows
([`apple-m5-j813-adt.tsv:158`](../hardware/apple-m5-j813-adt.tsv#L158 "dart")): two at +0x0 and +0x80000, each
0xc000 long, then two 0x4000 long. The stage reads them as `DART` 0
(`LLT`), `DART` 1 (`BLK`) and two `PSWR`
([test](../../userland/apple_stage1_proofs/src/tests/adt_dart_instance_tests.rs#L40 "several_dart_windows_are_each_described_and_no_mapper_taken")). The two sources agree on the second window
and differ on the first:

- m1n1 (`usb_dart_init` at 1c6e5d8) has the stream of the mapper on window 1 alone;
- the Linux t8112 tree (at 201be96) has stream 0 on the first, 1 on the second.

On the M5 macOS 26.7.3 (25G342) sets both up alike, with the controller on
stream 1 and stream 0 sent to it. The stage takes the two for a USB
controller only when both windows and the stream are those, and says so at
boot ([`adt_usb_dart.rs:53`](../../nonos-apple-stage1/src/adt_usb_dart.rs#L53 "pub fn find")).

The kernel `iommus` reader keeps each stream with its unit ([`read.rs:42`](../../src/arch/fdt/find/iommus/read.rs#L42 "iommus")), and a claim is
granted DMA behind two units only when both are DARTs in service that
cover their streams ([`verdict.rs:35`](../../src/hardware/broker/confine/verdict.rs#L35 "verdict")). The stage writes
no `iommus` for such a device yet, so it gets no DMA.

## Domains

[`set.rs:71`](../../src/arch/aarch64/iommu/dart/set.rs#L71 "DartSet") ([`set_domains.rs:41`](../../src/arch/aarch64/iommu/dart/set_domains.rs#L41 "attach"), [`src/arch/aarch64/iommu/dart/set_map.rs:59`](../../src/arch/aarch64/iommu/dart/set_map.rs#L59 "map")) is what the kernel
IOMMU contract drives. A DART is probed at boot without a write, and a
firmware-locked one is refused ([`set_unit.rs:38`](../../src/arch/aarch64/iommu/dart/set_unit.rs#L38 "probe")). It is reset, every stream off, only when a
device attaches and no other uses it: one firmware still uses keeps its streams
until then ([`set.rs:25`](../../src/arch/aarch64/iommu/dart/set.rs#L25 "DART")), one that lost its registers between two uses is set up anew ([`dart_again_tests.rs:20`](../../userland/apple_proofs/src/dart_again_tests.rs#L20 "a_dart_that_lost_its_registers_unused_is_set_up_for_the_next_device")).

A domain has one set of tables, built for the first DART a device of it
attaches to. A device behind two DARTs, as a USB controller of the M5 is,
has both walk those tables; a DART of another walk, a fifth DART and a
stream another domain holds are refused
([`dart_pair_tests.rs:60`](../../userland/apple_proofs/src/dart_pair_tests.rs#L60 "a_dart_of_another_walk_is_refused_without_a_write")). A map before that first attach has
no tables to go in and is refused. Maps are whole 16 KiB pages, device
address, physical address and length alike: a smaller grant would hand the
device the rest of the page around it. A map is all or none, and one whose
rollback cannot be flushed is [`src/arch/aarch64/iommu/dart/set_map.rs:58`](../../src/arch/aarch64/iommu/dart/set_map.rs#L58 "Stranded"). An unmap returns only once every
stream on the space is flushed, in every DART ([`dart_set_tests.rs:101`](../../userland/apple_proofs/src/dart_set_tests.rs#L101 "an_unmapped_page_is_flushed_before_unmap_returns")). Freeing a domain turns its streams off
before its tables go; a stream that does not go off keeps both. A flush
that sticks turns every stream of the domain off, in every DART, and the
domain takes no more maps. A later unmap ends that flush first, or fails ([test](../../userland/apple_proofs/src/dart_stuck_tests.rs#L27 "a_page_whose_flush_stuck_is_not_said_to_be_out_before_a_flush_is_done"))
([`dart_pair_tests.rs:91`](../../userland/apple_proofs/src/dart_pair_tests.rs#L91 "a_flush_stuck_in_either_dart_turns_the_device_off_in_both")). A stream whose attach flush stuck is off at once
([`dart_set_tests.rs:118`](../../userland/apple_proofs/src/dart_set_tests.rs#L118 "freeing_turns_every_stream_off_then_frees_every_table_or_keeps_both"), [`:137`](../../userland/apple_proofs/src/dart_set_tests.rs#L137 "a_stream_whose_attach_flush_stuck_is_off_at_once_and_its_tables_wait")).

The set stands behind `memory::iommu` ([`backend/state.rs:50`](../../src/arch/aarch64/iommu/dart/backend/state.rs#L50 "bring_up")). On aarch64 the
backend is the SMMUv3 when the tree SMMU comes into service, else the DARTs
when any does ([`report_dma_posture.rs:34`](../../src/arch/report_dma_posture.rs#L34 "bring_up")); the choice is made once, at
bring-up, before any domain exists. Tables are 16 KiB runs taken from the
frame allocator, aligned, zeroed and scrubbed when they go back
([`frames.rs:17`](../../src/arch/aarch64/iommu/dart/backend/frames.rs#L17 "DART")). The broker names a DART device by the DART phandle
and its stream ([`DeviceAddress::Dart`](../../src/memory/iommu/device.rs#L31 "Dart")), since each DART numbers its
streams from zero, and refuses a device whose DART is not in service
([`iommu_unit.rs:22`](../../src/arch/iommu_unit.rs#L22 "iommu_unit_in_service")). The capabilities say 16 KiB pages and the reach
of the narrowest DART ([`backend/query.rs:38`](../../src/arch/aarch64/iommu/dart/backend/query.rs#L38 "capabilities")).
