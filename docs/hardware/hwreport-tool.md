# `nonos hwreport`: the tool and its report

The parts built so far, what the tool reads and writes, and how a report becomes rows of the matrix.

## Built so far

| Part | Where | State |
|---|---|---|
| The report: one line per fact, scrubbed, parsed to the byte | `userland/nonos_hwreport` (`build`, `posture`, `pci`, `acpi`, `census`, `log`, `cpu`, `bench` and `driver`; [`report.rs:52`](../../userland/nonos_hwreport/src/report.rs#L52 "pci")) | done, `hwreport_proofs` |
| The challenge the TPM quotes over: BLAKE3 over a domain and the report | [`hwreport_seal challenge`](../../userland/hwreport_seal/src/challenge.rs#L23 "challenge") | done, `hwreport_proofs` |
| The receipt bundle: the report and the NONOSATT document | [`hwreport_seal bundle`](../../userland/hwreport_seal/src/bundle.rs#L22 "VERSION"), version 1 | done, `hwreport_proofs` |
| The tool that reads the machine and writes the report to a file in the home directory, with `--print` to the launcher, or with `--seal` the receipt | `userland/capsule_hwreport` | builds for x86_64; its argv, boot-flag, device-record, log and bandwidth decisions are tested exhaustively in `hwreport_proofs`; not yet registered as a Terminal tool, and on 2026-12-20 it has no `Capsule.mk` and no entry in `tools/nix/capsules.json`, so no image carries it |
| The digest a receipt is sent under: BLAKE3 over its own domain and the whole bundle | [`hwreport_seal digest`](../../userland/hwreport_seal/src/digest.rs#L26 "digest") | done, `hwreport_proofs` |
| `hwreport --send`: the code of the person, then the receipt handed to the carrier | `userland/capsule_hwreport` [`send`](../../userland/capsule_hwreport/src/send.rs), [`carrier`](../../userland/capsule_hwreport/src/carrier.rs), [`typed`](../../userland/capsule_hwreport/src/typed.rs) | builds for x86_64; the code and the words of the carrier tested in `hwreport_proofs`; not yet run on a machine |
| The carrier: RECEIPT on nonos.prove.fetch, sent over Nym or Tor only with the kernel approval | `userland/capsule_prove_fetch` [`desk/receipt.rs`](../../userland/capsule_prove_fetch/src/desk/receipt.rs), `carry.rs`; `nonos_proof_abi` [`wire::fetch`](../../userland/nonos_proof_abi/src/wire/mod.rs#L18 "fetch") | done, `proof_abi_proofs`; with no relay pinned it answers `NO_RELAY` ([`userland/capsule_prove_fetch/src/carry.rs:52`](../../userland/capsule_prove_fetch/src/carry.rs#L52 "NO_RELAY")) |

## What the tool does

`hwreport` reads, in one pass: the boot flags (profile and DMA posture) from
MkProcStat ([`read/boot.rs:17`](../../userland/capsule_hwreport/src/read/boot.rs#L17 "MkProcStat")), the measured ACPI tables and the boot census ([`read/kernel.rs:40-44`](../../userland/capsule_hwreport/src/read/kernel.rs#L40-L44 "acpi")), the devices the broker
shows it ([`read/devices.rs:29`](../../userland/capsule_hwreport/src/read/devices.rs#L29 "pci")), CPUID, the TPM maker and firmware (MkTpmVendor, [`read/tpm.rs:27`](../../userland/capsule_hwreport/src/read/tpm.rs#L27 "mk_tpm_vendor")), and the last whole `[SMBIOS] ` line of the boot
log ([`pure/smbios.rs:23`](../../userland/capsule_hwreport/src/pure/smbios.rs#L23 "PREFIX")). It measures
`mem-read` and `mem-copy` over a 64 MiB buffer, repeating each pass until a
quarter second has gone by, at most 64 runs ([`read/bench.rs:33-35`](../../userland/capsule_hwreport/src/read/bench.rs#L33-L35 "BYTES")). By default it writes the report, offline, to
a file in the home directory of the person running it,
`/home/nonos/hwreport-<build>-<n>.txt`, with `n` the lowest that names no
file there ([`pure/save.rs:25`](../../userland/capsule_hwreport/src/pure/save.rs#L25 "HOME")). Each name is tried with a create-only open (`O_EXCL`,
`vfs::write_new`, [`save.rs:61`](../../userland/capsule_hwreport/src/save.rs#L61 "write_new")), so a name another writer takes at the same moment is
passed over and nothing is overwritten, and a write that fails leaves
no partial file; then it shows the path and the
exact report bytes to its launcher through MkPrivateWrite ([`out.rs:31`](../../userland/capsule_hwreport/src/out.rs#L31 "mk_private_write")). NONOS has one
home, `/home/nonos`, which the Terminal and the desktop both name, and a
tool capsule is handed no environment, so that is the home. The file is
written through the vfs client of `nonos_app_skeleton`, as other tools
write theirs, and kept on the disk when the boot has one. `--print`
writes the report to the launcher alone, with no file (the flags: [`pure/args.rs:61-64`](../../userland/capsule_hwreport/src/pure/args.rs#L61-L64 "PRINT")). The file holds the
report alone: a receipt goes into a file only with `--with-receipt`,
which first warns that a receipt identifies the machine, and names the
file `hwreport-<build>-<n>.receipt`. With `--seal` it asks
`mk_attest_doc` for a quote over the challenge of the report ([`seal.rs:35`](../../userland/capsule_hwreport/src/seal.rs#L35 "mk_attest_doc")) and writes
the receipt to the launcher instead. It refuses to write a
receipt to a terminal, because a receipt is bytes for a file ([`failed.rs:34`](../../userland/capsule_hwreport/src/failed.rs#L34 "seal")). Every kernel
refusal ends the run with its own exit code and message, and the message
carries the errno. A report that is missing a part is never written.

Still to do before it runs from the Terminal: its Capsule.mk, its manifest
and capabilities (AttestRead, DeviceEnum, and FileSystem for the file), and its entry in
`src/userspace/tool_capsules/first_party.rs`. Each capsule in
`tools/nix/capsules.json` has its own publisher key pair, and its signed
certificate, manifest and trailer are baked into the kernel from
`nonos-data/trust/capsules/`. Making the key of the hwreport and signing those three
files is key work, done by the release signer and by no build step. Until then, the capsule builds and is tested, but no
image carries it.

## Reading a report into matrix rows

`tools/hwmatrix/report.py` reads a `NONOS-HWREPORT 1` text into evidence
rows for the hardware matrix ([`report.py:91`](../../tools/hwmatrix/report.py#L91 "rows")):

```text
python3 -m hwmatrix report FILE...     (from tools/)
```

It prints one tab-separated heading, then a row a `driver` line and a row
a PCI function no driver line names: the CPU family and model from leaf 1
(`06/9e`), the chip `vendor:device`, its class, the driver, `bound`,
`failed` or `none`, the reason, the census verdict, the build commit and
the image digest, `-` where the report has none. Each line is checked
whole against the grammar of its kind ([`report_grammar.py:66`](../../tools/hwmatrix/report_grammar.py#L66 "kind_word")), as the Rust
parser checks it: an unknown kind, an unknown or extra field, a log line
or census reason that holds a value the scrub masks or a word that puts a
line out, a second `cpu`, `tpm` or `image` line, or a wrong count refuses
the whole file, named by its line, and the file gives no row. A refusal
names the kind only when it is a short lower-case word, so no text of the
report is repeated. No log text and no reason text of a report is carried
into a row. The exit status is the number of files refused.
A `bench` line is read as the Rust parser reads it: a figure of two
significant digits, each name with its own unit, and a run count that
fits 32 bits. `tools/hwmatrix/test_report.py` holds the fixtures in
[`tools/hwmatrix/fixtures/`](../../tools/hwmatrix/fixtures), among them a report with a MAC and one with a
serial in an unknown line, both refused; `matrix_fixture_tests.rs` in
`hwreport_proofs` ([`matrix_fixture_tests.rs:30`](../../userland/hwreport_proofs/src/matrix_fixture_tests.rs#L30 "the_good_fixtures_parse")) runs the Rust parser over the same files and holds it
to the same answers, at the same line.
