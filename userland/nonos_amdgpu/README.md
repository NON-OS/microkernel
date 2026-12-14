# nonos_amdgpu

The parts of an AMD RDNA2 and RDNA3 GPU driver that need no card: which PCI
display functions it takes, the register map its init path reads, a VRAM
allocator that hands no owner the bytes of another, the command ring and PM4
framing, and firmware measurement into PCR 14. It touches no register; it
decides from values a capsule reads what the capsule may do next, for row G1
of the [GPU roadmap](../../docs/roadmap/gpu.md) ([`src/lib.rs:17`](src/lib.rs#L17 "G1")).
It is `no_std` and allocation-free; its one dependency is `nonos_hash` for
SHA-256 ([`Cargo.toml`](Cargo.toml)). No capsule in the tree links it yet.

## What it holds

| Module | Role |
|---|---|
| [`pci`](src/pci/table.rs#L20 "VENDOR_AMD") | the id table and the RDNA family of each listed id |
| [`regs::bar`](src/regs/bar.rs#L24 "VRAM_BAR") | the three memory BARs (registers BAR 5, doorbells BAR 2, VRAM aperture) and the layout check |
| [`regs::offsets`](src/regs/offsets.rs#L24 "Reg"), [`regs::discovery`](src/regs/discovery.rs#L23 "TMR_OFFSET"), [`regs::gc`](src/regs/gc.rs#L26 "IpReg") | the registers that answer before IP discovery, the discovery binary header and checksum, and GC registers resolved through segment bases |
| [`vram`](src/vram/place.rs#L24 "align_up") | first-fit placement per owner; a region is zeroed before it rejoins the free space ([`free`](src/vram/free.rs#L27 "free")) |
| [`ring::pointers`](src/ring/pointers.rs#L26 "RING_MIN") | a power-of-two ring; one slot stays empty, so equal pointers mean empty |
| [`ring::pm4`](src/ring/pm4.rs#L26 "BODY_MAX"), [`ring::frame`](src/ring/frame.rs#L26 "Frame") | the PM4 type-3 header, and a walk that refuses a ring that does not frame into whole packets before the doorbell |
| [`firmware::manifest`](src/firmware/manifest.rs#L23 "NAME_MAX"), [`firmware::measure`](src/firmware/measure.rs#L25 "PCR_FIRMWARE") | a blob loads only when its SHA-256 is on the manifest under its name, and is recorded for PCR 14 first |
| [`data/firmware_manifest.txt`](data/firmware_manifest.txt) | the manifest, empty: every blob is refused until a linux-firmware commit is chosen |

## What its tests prove

| File | Property | Cite |
|---|---|---|
| `tests/pci.rs` | each of the 65536 device ids is taken with its family or refused by name | [pci](tests/pci.rs#L28 "every_device_id_is_taken_or_refused_by_name") |
| `tests/regs_bar.rs`, `tests/regs_discovery.rs` | a Navi 21 layout passes and each wrong BAR is refused with its index; a well-formed discovery header parses | [bar](tests/regs_bar.rs#L34 "a_navi21_layout_passes"), [discovery](tests/regs_discovery.rs#L35 "a_well_formed_header_parses") |
| `tests/ring_pm4.rs` | every header round-trips and matches the Linux `PACKET3` formula | [pm4](tests/ring_pm4.rs#L28 "every_header_round_trips_and_matches_packet3") |
| `tests/ring_frames.rs`, `tests/ring_wrap.rs` | packets frame back from every start and split; every wrap case of rings of 4 to 32 dwords | [frames](tests/ring_frames.rs#L35 "two_packets_frame_back_from_every_position"), [wrap](tests/ring_wrap.rs#L47 "every_write_from_every_position") |
| `tests/vram_exhaustive.rs`, `tests/vram_property.rs` | every four-step sequence over six pages, and long random runs, keep the rules of an allocator written apart | [exhaustive](tests/vram_exhaustive.rs#L60 "every_four_step_sequence_keeps_the_rules"), [random](tests/vram_property.rs#L61 "random_runs_keep_the_rules") |
| `tests/vram_edges.rs` | revoking a grant frees and zeroes all it held | [edges](tests/vram_edges.rs#L62 "revoking_a_grant_frees_and_zeroes_all_it_held") |
| `tests/firmware.rs` | the shipped manifest parses and lists nothing; the crate has no dependency that could fetch a blob | [firmware](tests/firmware.rs#L31 "the_shipped_manifest_parses_and_lists_nothing_yet") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/nonos_amdgpu/Cargo.toml
```

Run on 2026-12-14: 41 tests passed, 0 failed.

## Limits

Row G1 is open: no driver capsule uses this crate and no card has been
brought up. The roadmap says G1 to G8 can be built but not passed until test
hardware is available ([GPU roadmap](../../docs/roadmap/gpu.md)).
