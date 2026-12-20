# Firmware replay corpus: source and replay

Where the firmware tables come from, under what licence, and how the host replays them.

## Source and licence

| What | Where | Licence |
|---|---|---|
| ACPI tables of 662 machines, as acpidump wrote them | [github.com/linuxhw/ACPI](https://github.com/linuxhw/ACPI) at commit `d6d30c6ef6f45506567f25a302c64f009d8f5f4e` (5 January 2025), collected by the Linux Hardware Project (linux-hardware.org) from its users' `hw-probe -dump-acpi` uploads | CC BY 4.0 |
| The same machines' PCI functions, from `lspci -vvnn` | [github.com/linuxhw/LsPCI](https://github.com/linuxhw/LsPCI) at commit `716d5be960ffcac591ebb3309361bdce17cf6079` (7 January 2025), filed under the same hardware ids. The first report of each machine in path order is used. | CC BY 4.0 |

Every table is read back from acpidump text output byte for byte by
`tools/acpi_corpus`. A dump that cannot be read back exactly is refused by
name, never patched. Only DSDT, SSDT, APIC (MADT), FACP (FADT), MCFG, DMAR
and IVRS are kept. The license and product-key tables (SLIC, MSDM) and the
rest stay in the source.

Eleven machines' tables are committed under
`userland/acpi_replay_proofs/corpus`, with their source paths in
`manifest.tsv` and the attribution in `NOTICE`, so `cargo test` replays real
firmware without the network. `nonos-ci/acpi-replay.sh` fetches the pinned
commit and replays every machine.

## What is replayed, and how

The replay is the `userland/acpi_replay_proofs` crate. It mounts these kernel
files by `#[path]`, the way the proof crates do, so it runs the shipping
source:

| Table | Kernel code fed | Cut and gate, as the kernel parser applies them |
|---|---|---|
| FADT | `hw/fadt_decode.rs` `decode_fadt` | cut to 1024 bytes (`parser/fadt.rs`) |
| MADT | `parser/madt/walk.rs` `structures` | cut to `MAX_TABLE_BYTES` |
| MCFG | `parser/other/mcfg_decode.rs` `windows` | cut to `MAX_TABLE_BYTES` |
| DMAR | `dmar_walk.rs` `walk_structures`, `dmar_parse.rs` `parse_drhd`, `dmar_rmrr.rs` `parse_rmrr`, `dmar_andd.rs` `parse_andd` | dropped on a bad checksum |
| IVRS | `ivrs_walk.rs` `walk`, `ivhd_scope.rs` `spans` | dropped on a bad checksum, cut to 64 KiB |
| DSDT, SSDTs | `nonos_aml`: `Machine::load_table` for each block, DSDT first, as `capsule_acpi/src/boot/load.rs` loads them | the header of the interpreter itself, checksum and order checks |

The MADT per-structure readers take raw pointers. What keeps them inside
the table is `structures`, so that is what is replayed.

The host of the interpreter has no hardware behind it. Every region read is
refused, every write is declined, and no table is admitted at run time. The
FACS Global Lock is a word that no firmware contends for. Load-time code that
needs an answer from the machine meets the same refusal the capsule gives a
region it holds no grant for. A table taken here can still meet different
answers on its machine.

The default budgets (`ExecLimits::DEFAULT`) are the ones every DSDT loads
under. A first run of the replay stopped 319 DSDTs with `aml-budget`. The
cause was the replay host, not the budget. Its Global Lock answered every take
with the new word, which by the `Host` contract means the take was lost, so
each `Lock` field waited out the time budget. With the word kept as a
compare-and-swap, every DSDT loads at the same limits.

`examples/budget_census.rs` gives both figures from one run, loading each
DSDT alone under the old answer ([`userland/acpi_replay_proofs/src/lost_take.rs`](../../userland/acpi_replay_proofs/src/lost_take.rs)) and under the kept word.
The command is
`cargo run --release --example budget_census -- target/acpi-corpus`, run in
`userland/acpi_replay_proofs` on the corpus `nonos-ci/acpi-replay.sh` makes.
At the commit that adds the example, it printed: 662 DSDTs, 319
stop at the budget under the old answer and 0 under the kept word.
`tests/lock_word.rs` pins the same pair on the ASRock H170 Pro4S DSDT in the
committed subset.

Then every prefix of every fixed table goes to its decoder as a slice of
exactly that many bytes, while the length field of the header still claims the
whole table. A decoder that trusted the field over the slice would read past
the end and panic. In the tests, the SSDTs of up to 4 KiB in the committed
subset are also cut at every byte, with the length and checksum made to agree,
so the grammar of the interpreter meets every short body.
