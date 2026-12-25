# acpi_replay_proofs

Real machines' ACPI tables and PCI lists, replayed on the host into the table decoders of the kernel, the AML interpreter `capsule_acpi` runs, and the device matcher. The decoders are mounted by `#[path]`, so the replay runs the shipping source ([`Cargo.toml:6`](Cargo.toml#L6 "path")). Each table goes in behind `catch_unwind`, so a panic is counted, not fatal, and the result per table is taken, refused or panicked ([`src/replay.rs:3`](src/replay.rs#L3 "catch_unwind"), [`src/outcome.rs:19`](src/outcome.rs#L19 "taken")). The corpus and its method are in [the hardware corpus page](../../docs/hardware/corpus.md).

## What it holds

| Path | Holds |
|---|---|
| [`src/kernel/`](src/kernel/mod.rs) | the pure ACPI decoders of the kernel, by path |
| [`src/hardware/inventory/`](src/hardware/inventory/mod.rs) | the class and id classifier and the family-to-driver table, by path |
| [`src/tables.rs`](src/tables.rs) | each fixed table cut and gated as the kernel parser does: FADT to 1024 bytes, IVRS to 64 KiB, DMAR and IVRS dropped on a bad checksum ([`tables.rs:3`](src/tables.rs#L3 "FADT")) |
| [`src/aml.rs`](src/aml.rs) | DSDT then each SSDT through `nonos_aml`, as `capsule_acpi` loads them |
| [`src/replay.rs`](src/replay.rs), [`src/sweep.rs`](src/sweep.rs) | one whole machine; every table cut short with its length field still claiming the whole ([`sweep.rs:2`](src/sweep.rs#L2 "prefix")) |
| [`src/pci.rs`](src/pci.rs), [`src/pci_summary.rs`](src/pci_summary.rs) | PCI functions through `classify_family` and `family_driver` |
| [`src/lost_take.rs`](src/lost_take.rs) | the earlier host whose Global Lock answer was wrong, kept to measure it |
| [`src/bin/acpi_replay.rs`](src/bin/acpi_replay.rs) | `acpi-replay CORPUS [REPORT.tsv]` over every machine ([`acpi_replay.rs:23`](src/bin/acpi_replay.rs#L23 "usage")) |
| [`examples/budget_census.rs`](examples/budget_census.rs) | each DSDT alone at `ExecLimits::DEFAULT` |
| [`examples/scan_cost.rs`](examples/scan_cost.rs) | the boot's ACPI scan timed per machine and step: load, `_REG`, `_PIC`, the `_STA` and `_INI` walk, the inventory |
| [`scan_cost.py`](scan_cost.py), [`test_scan_cost.py`](test_scan_cost.py) | that scan at two commits, built from one example and run in turn, compared |
| [`corpus/`](corpus) | 14 entries, the committed machines and their PCI list |

## What it proves

| Test | Property |
|---|---|
| [`replay.rs`](tests/replay.rs) | every committed table replays and only the listed ones refuse; every prefix of every fixed table; cuts of the smaller definition blocks; a resealed cut checks ([`replay.rs:25`](tests/replay.rs#L25 "every_table_replays_and_only_the_listed_refuse")) |
| [`lock_word.rs`](tests/lock_word.rs) | the FACS Global Lock is a compare-and-swap returning the word found; every committed DSDT loads within the default budget ([`lock_word.rs:30`](tests/lock_word.rs#L30 "every_committed_dsdt_loads_within_the_default_budget")) |
| [`matcher.rs`](tests/matcher.rs) | the device matcher on the committed PCI lists and on every class byte for every vendor seen ([`matcher.rs:34`](tests/matcher.rs#L34 "every_class_byte_for_every_vendor_seen")) |
| [`svga_ports.rs`](tests/svga_ports.rs) | SVGA ports in BAR0 for VMware and BAR1 for VirtualBox; the fixed VBoxVGA DISPI ports are never taken as the window ([`svga_ports.rs:34`](tests/svga_ports.rs#L34 "vboxvga_fixed_dispi_ports_are_not_the_window")) |
| [`heap_peak.rs`](tests/heap_peak.rs) | the boot's ACPI scan of every committed machine, each block charged as the capsule's heap holds it, peaks within the 8 MiB that heap maps when it starts, with every size class's free list full on top: no machine needs the heap to grow, and half its 16 MiB cap is left ([`heap_peak.rs:72`](tests/heap_peak.rs#L72 "the_scan_of_every_committed_machine_fits_in_the_heap_as_it_starts")) |
| [`boot_lines.rs`](tests/boot_lines.rs) | with every region refused, one boot's scan says each step's failures in one line of counts, each refused region once for the whole boot by capsule_acpi's own rule (`host/told.rs`, at most its bound and one line more), and the device list stands ([`boot_lines.rs:128`](tests/boot_lines.rs#L128 "a_boot_says_each_failure_once_and_acpi_stands")) |
| [`skylake_lpss.rs`](tests/skylake_lpss.rs) | regression for HW-T2-001: an SSDT whose package length overruns its entries loads, and the table after it too ([`skylake_lpss.rs:2`](tests/skylake_lpss.rs#L2 "HW-T2-001")) |

## Run it

```sh
cargo test --manifest-path userland/acpi_replay_proofs/Cargo.toml
cargo run --release --manifest-path userland/acpi_replay_proofs/Cargo.toml --bin acpi-replay -- CORPUS report.tsv
nix build .#checks.x86_64-linux.proofs-acpi_replay_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 13 passed, 0 failed, about 60 s with the build. The interpreter is built at `opt-level = 3` in every profile so its stack budget meets the frames of the capsule ([`Cargo.toml:30`](Cargo.toml#L30 "opt-level")).

## The scan's cost

```sh
python3 userland/acpi_replay_proofs/scan_cost.py                 # the start of today against HEAD
python3 userland/acpi_replay_proofs/scan_cost.py --before HEAD   # one commit against itself: the noise
```

Run here on 2026-12-24, the start of the day (`df6818a6d`) against `898de1e8f`, fastest of 9 rounds of 11 runs on 4 host CPUs: the 11 machines took 14943 µs before and 14940 µs after, the same within the noise. Two more runs gave -0.8% and -0.2%; one commit against itself gave -0.6%, +0.0% and +0.1%. Every step found the same count of tables, `_INI`s and devices at both. A machine takes 0.4 to 3.5 ms; loading is about 60% of it, the `_STA` and `_INI` walk and the inventory near 20% each. These are a host's figures with no hardware answering, not a boot's.

## The scan's heap

Run here on 2026-12-25 (`cargo test --test heap_peak -- --nocapture`): the largest machine, `FC0103F0D68C` with 260 220 bytes of AML, peaks at 3 334 560 bytes and holds 3 214 908 after; `418B3B8D51D7` (166 980 bytes) peaks at 2 852 908; the other nine stay under 810 000. That is 12 to 17 bytes of heap for each byte of AML; at that rate a machine past about 500 kB of AML would make the heap grow, and one past about 1 MB would reach its cap; the corpus committed has none.
## The lines a boot says of what failed

Run here on 2026-12-25 (`cargo test --test boot_lines -- --nocapture`), every region refused: `418B3B8D51D7` meets 150 refusals and 71 failed `_INI` and `_STA` across the steps, and says 6 refused regions and 3 step lines; the other ten meet 18 to 75 refusals and say 2 to 9 regions and 2 to 4 step lines. Every machine still lists its devices (56 to 194). The step lines are counted by the steps' own rule (one line each, `boot/bringup_say.rs`), not read from the capsule's log.

## Limits

- Only the committed machines run under `cargo test`; the full corpus of [the corpus page](../../docs/hardware/corpus.md) runs through the binary.
- The replay host answers no hardware: AML that reads a register sees `NoHardware` ([`src/aml.rs:21`](src/aml.rs#L21 "NoHardware")).
- A table that loads is not a machine that boots; behaviour after load is not compared with firmware.
