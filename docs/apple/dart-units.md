# The M5 DART: units and domains

This page covers driving one DART unit, finding the units in the ADT, and
the domains a device is confined to.

## One unit

`Dart::reset` reads the geometry, then the PROTECT register. If firmware
locked the TTBRs and TCRs (bit 0), it refuses and writes nothing.
Otherwise, as Linux does, it:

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
the kernel tree. Every DART on the M5 has three to eight register
windows, named by its `instance` property: 16 bytes a window, a fourcc
stored byte-reversed, an index and an 8-byte name. Beside the DART window
are power-state windows (`PSWR`) and on some a DMA address filter
(`DAPF`) or an `SMMU` window. The stage uses the DART windows: a node
with several (`dart-usb0` and `-usb1`, `dart-ave`, `dart-isp`,
`dart-ane`) has each described as a DART of its own, 36 instances on the
M5, but none of its mappers is taken until a device class says which
instance a stream is on. A node of several windows and no `instance` is
left out. A window whose end runs past the address space refuses every
DART, as the kernel finder refuses it. An `instance` not 16 bytes a window, or naming no DART window,
refuses every DART.

### DARTs of several DART windows (row A-9a)

USB-C needs `dart-usb0` and `dart-usb1`. On the M5 each has four windows:
`DART` 0 (named `LLT`) at +0x0 and `DART` 1 (named `BLK`) at +0x80000,
each 0xc000 long, then two `PSWR`. Its one mapper, `mapper-usb0`, is
stream 1, and the `sid` of the node is `<1, 14>`. The two sources agree on the
second window and differ on the first:

- m1n1 (its `usb.c` at 1c6e5d8, `usb_dart_init`) programs window 1 alone,
  with the stream of the mapper;
- Asahi the Linux t8112 tree (at 201be96) gives the controller both,
  `iommus = <&dwc3_0_dart_0 0>, <&dwc3_0_dart_1 1>`: stream 0 on the
  first instance, stream 1 on the second.

The stage describes each DART window of such a node as its own DART in
the kernel tree, with its own phandle. The kernel `iommus` reader
takes one unit and refuses a list of several, so a device behind such a
DART gets no DMA (below).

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
before its tables go; a stream that does not go off keeps both. A stream
whose attach flush stuck is that of the domain, so it goes off with the domain.

The set stands behind `memory::iommu` (`backend/`). On aarch64 the backend
is the SMMUv3 when the tree SMMU comes into service, else the DARTs when
any does; the choice is made once, at bring-up, before any domain exists.
Tables are 16 KiB runs taken from the frame allocator, aligned, zeroed and
scrubbed when they go back. The broker names a DART device by the DART
phandle and its stream (`DeviceAddress::Dart`), since each DART numbers its
streams from zero, and refuses a device whose DART is not in service. The
capabilities say 16 KiB pages and the reach of the narrowest DART.
