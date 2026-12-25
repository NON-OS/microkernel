# Firmware replay corpus: source and replay

Where the firmware tables come from, under what licence, and how the host replays them.

## Source and licence

| What | Where | Licence |
|---|---|---|
| ACPI tables of 662 machines, as acpidump wrote them | [github.com/linuxhw/ACPI](https://github.com/linuxhw/ACPI) at commit `d6d30c6ef6f45506567f25a302c64f009d8f5f4e` (5 January 2025, pinned in [`acpi-replay.sh:19`](../../nonos-ci/acpi-replay.sh#L19 "commit")), collected by the Linux Hardware Project (linux-hardware.org) from its users' `hw-probe -dump-acpi` uploads | CC BY 4.0 |
| The same machines' PCI functions, from `lspci -vvnn` | [github.com/linuxhw/LsPCI](https://github.com/linuxhw/LsPCI) at commit `716d5be960ffcac591ebb3309361bdce17cf6079` (7 January 2025, [`acpi-replay.sh:22`](../../nonos-ci/acpi-replay.sh#L22 "pci_commit")), filed under the same hardware ids. The first report of each machine in path order is used. | CC BY 4.0 |

Every table is read back from acpidump text output byte for byte by
`tools/acpi_corpus`. A dump that cannot be read back exactly is refused by
name, never patched. Only DSDT, SSDT, APIC (MADT), FACP (FADT), MCFG, DMAR
and IVRS are kept ([`tools/acpi_corpus/__main__.py:39`](../../tools/acpi_corpus/__main__.py#L39 "KEEP")). The license and product-key tables (SLIC, MSDM) and the
rest stay in the source.

Eleven machines' tables are committed under
`userland/acpi_replay_proofs/corpus`, with their source paths in
[`manifest.tsv`](../../userland/acpi_replay_proofs/corpus/manifest.tsv) and the attribution in
[`NOTICE`](../../userland/acpi_replay_proofs/corpus/NOTICE), so `cargo test` replays real
firmware without the network. `nonos-ci/acpi-replay.sh` fetches the pinned
commit and replays every machine ([`acpi-replay.sh:19`](../../nonos-ci/acpi-replay.sh#L19 "commit")).

## What is replayed, and how

The replay is the `userland/acpi_replay_proofs` crate. It mounts these kernel
files by `#[path]`, the way the proof crates do, so it runs the shipping
source ([`kernel/mod.rs:8`](../../userland/acpi_replay_proofs/src/kernel/mod.rs#L8 "path")):

| Table | Kernel code fed | Cut and gate, as the kernel parser applies them |
|---|---|---|
| FADT | [`decode_fadt`](../../src/arch/x86_64/acpi/hw/fadt_decode.rs#L192 "decode_fadt") | cut to 1024 bytes ([`fadt.rs:30`](../../src/arch/x86_64/acpi/parser/fadt.rs#L30 "MAX_FADT_BYTES")) |
| MADT | [`structures`](../../src/arch/x86_64/acpi/parser/madt/walk.rs#L29 "structures") | cut to `MAX_TABLE_BYTES` ([`src/arch/x86_64/acpi/parser/madt/parse.rs:39`](../../src/arch/x86_64/acpi/parser/madt/parse.rs#L39 "MAX_TABLE_BYTES")) |
| MCFG | [`windows`](../../src/arch/x86_64/acpi/parser/other/mcfg_decode.rs#L40 "windows") | cut to `MAX_TABLE_BYTES` ([`src/arch/x86_64/acpi/parser/other/raw_table.rs:36`](../../src/arch/x86_64/acpi/parser/other/raw_table.rs#L36 "MAX_TABLE_BYTES")) |
| DMAR | [`walk_structures`](../../src/arch/x86_64/acpi/parser/other/dmar_walk.rs#L50 "walk_structures"), [`parse_drhd`](../../src/arch/x86_64/acpi/parser/other/dmar_parse.rs#L29 "parse_drhd"), [`parse_rmrr`](../../src/arch/x86_64/acpi/parser/other/dmar_rmrr.rs#L50 "parse_rmrr"), [`parse_andd`](../../src/arch/x86_64/acpi/parser/other/dmar_andd.rs#L44 "parse_andd") | dropped on a bad checksum ([`dmar.rs:49`](../../src/arch/x86_64/acpi/parser/other/dmar.rs#L49 "validate_checksum")) |
| IVRS | [`walk`](../../src/arch/x86_64/acpi/parser/other/ivrs_walk.rs#L40 "walk"), [`spans`](../../src/arch/x86_64/acpi/parser/other/ivhd_scope.rs#L41 "spans") | dropped on a bad checksum ([`ivrs.rs:55`](../../src/arch/x86_64/acpi/parser/other/ivrs.rs#L55 "validate_checksum")), cut to 64 KiB ([`ivrs.rs:29`](../../src/arch/x86_64/acpi/parser/other/ivrs.rs#L29 "MAX_IVRS_BYTES")) |
| DSDT, SSDTs | `nonos_aml`: [`Machine::load_table`](../../userland/nonos_aml/src/exec/evaluate.rs#L41 "load_table") for each block, DSDT first, as [`capsule_acpi/src/boot/load.rs:35`](../../userland/capsule_acpi/src/boot/load.rs#L35 "load_table") loads them | the header of the interpreter itself, checksum and order checks |

The MADT per-structure readers take raw pointers. What keeps them inside
the table is `structures`, so that is what is replayed.

The host of the interpreter has no hardware behind it ([`aml.rs:21`](../../userland/acpi_replay_proofs/src/aml.rs#L21 "NoHardware")). Every region read is
refused, every write is declined, and no table is admitted at run time ([`userland/acpi_replay_proofs/src/aml.rs:73`](../../userland/acpi_replay_proofs/src/aml.rs#L73 "admit_table")). The
FACS Global Lock is a word that no firmware contends for. Load-time code that
needs an answer from the machine meets the same refusal the capsule gives a
region it holds no grant for. A table taken here can still meet different
answers on its machine.

The default budgets (`ExecLimits::DEFAULT`, [`userland/nonos_aml/src/exec/limits.rs:47`](../../userland/nonos_aml/src/exec/limits.rs#L47 "DEFAULT")) are the ones every DSDT loads
under. A first run of the replay stopped 319 DSDTs with `aml-budget`. The
cause was the replay host, not the budget. Its Global Lock answered every take
with the new word, which by the `Host` contract means the take was lost, so
each `Lock` field waited out the time budget. With the word kept as a
compare-and-swap ([`userland/acpi_replay_proofs/src/aml.rs:76`](../../userland/acpi_replay_proofs/src/aml.rs#L76 "lock_word")), every DSDT loads at the same limits.

`examples/budget_census.rs` gives both figures from one run ([`budget_census.rs:41-42`](../../userland/acpi_replay_proofs/examples/budget_census.rs#L41-L42 "old")), loading each
DSDT alone under the old answer ([`userland/acpi_replay_proofs/src/lost_take.rs:16`](../../userland/acpi_replay_proofs/src/lost_take.rs#L16 "LostTake")) and under the kept word.
The command is
`cargo run --release --example budget_census -- target/acpi-corpus`, run in
`userland/acpi_replay_proofs` on the corpus `nonos-ci/acpi-replay.sh` makes.
At the commit that adds the example, it printed: 662 DSDTs, 319
stop at the budget under the old answer and 0 under the kept word.
`tests/lock_word.rs` pins the same pair on the ASRock H170 Pro4S DSDT in the
committed subset ([`lock_word.rs:47`](../../userland/acpi_replay_proofs/tests/lock_word.rs#L47 "the_budget_stop_was_the_lock_word")).

Then every prefix of every fixed table goes to its decoder as a slice of
exactly that many bytes, while the length field of the header still claims the
whole table. A decoder that trusted the field over the slice would read past
the end and panic. In the tests, the SSDTs of up to 4 KiB in the committed
subset are also cut at every byte, with the length and checksum made to agree,
so the grammar of the interpreter meets every short body ([`sweep.rs:2-7`](../../userland/acpi_replay_proofs/src/sweep.rs#L2-L7 "Every")).
