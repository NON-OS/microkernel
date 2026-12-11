# `nonos hwreport`: what it reads, what it signs, what is still open

Tier 3 of the hardware evidence (`docs/roadmap/hardware.md`): on a real
machine, `nonos hwreport` takes the device inventory, the selftest and the
benchmarks, and writes a receipt the machine TPM signed. The published
compatibility list is made only of these receipts. This page records how
each part is built from what the tree already has, and names the parts that
need the maintainers' decision before they can exist.

## Built so far

| Part | Where | State |
|---|---|---|
| The report: one line per fact, scrubbed, parsed to the byte | `userland/nonos_hwreport` (`build`, `posture`, `pci`, `acpi`, `census`, `log`, `cpu`, `bench` and `driver`) | done, `hwreport_proofs` |
| The challenge the TPM quotes over: BLAKE3 over a domain and the report | `userland/hwreport_seal` `challenge` | done, `hwreport_proofs` |
| The receipt bundle: the report and the NONOSATT document | `userland/hwreport_seal` `bundle`, version 1 | done, `hwreport_proofs` |
| The tool that reads the machine and writes the report to a file in the home directory, with `--print` to the launcher, or with `--seal` the receipt | `userland/capsule_hwreport` | builds for x86_64; its argv, boot-flag, device-record, log and bandwidth decisions are tested exhaustively in `hwreport_proofs`; not yet registered as a Terminal tool |
| The digest a receipt is sent under: BLAKE3 over its own domain and the whole bundle | `userland/hwreport_seal` `digest` | done, `hwreport_proofs` |
| `hwreport --send`: the code of the person, then the receipt handed to the carrier | `userland/capsule_hwreport` `send`, `carrier`, `typed` | builds for x86_64; the code and the words of the carrier tested in `hwreport_proofs`; not yet run on a machine |
| The carrier: RECEIPT on nonos.prove.fetch, sent over Nym or Tor only with the kernel approval | `userland/capsule_prove_fetch` `desk/receipt.rs`, `carry.rs`; `nonos_proof_abi` `wire::fetch` | done, `proof_abi_proofs`; no relay is pinned, so it answers `NO_RELAY` |

## What the tool does

`hwreport` reads, in one pass: the boot flags (profile and DMA posture) from
MkProcStat, the measured ACPI tables, the boot census, the devices the broker
shows it, CPUID, the TPM maker and firmware (MkTpmVendor), and the last whole `[SMBIOS] ` line of the boot
log. It measures
`mem-read` and `mem-copy` over a 64 MiB buffer, repeating each pass until a
quarter second has gone by. By default it writes the report, offline, to
a file in the home directory of the person running it,
`/home/nonos/hwreport-<build>-<n>.txt`, with `n` the lowest that names no
file there. Each name is tried with a create-only open (`O_EXCL`,
`vfs::write_new`), so a name another writer takes at the same moment is
passed over and nothing is overwritten, and a write that fails leaves
no partial file; then it shows the path and the
exact report bytes to its launcher through MkPrivateWrite. NONOS has one
home, `/home/nonos`, which the Terminal and the desktop both name, and a
tool capsule is handed no environment, so that is the home. The file is
written through the vfs client of `nonos_app_skeleton`, as other tools
write theirs, and kept on the disk when the boot has one. `--print`
writes the report to the launcher alone, with no file. The file holds the
report alone: a receipt goes into a file only with `--with-receipt`,
which first warns that a receipt identifies the machine, and names the
file `hwreport-<build>-<n>.receipt`. With `--seal` it asks
`mk_attest_doc` for a quote over the challenge of the report and writes
the receipt to the launcher instead. It refuses to write a
receipt to a terminal, because a receipt is bytes for a file. Every kernel
refusal ends the run with its own exit code and message, and the message
carries the errno. A report that is missing a part is never written.

Still to do before it runs from the Terminal: its Capsule.mk, its manifest
and capabilities (AttestRead, DeviceEnum, and FileSystem for the file), and its entry in
`src/userspace/tool_capsules/registry.rs`. Each capsule in
`tools/nix/capsules.json` has its own publisher key pair, and its signed
certificate, manifest and trailer are baked into the kernel from
`nonos-data/trust/capsules/`. Making the key of the hwreport and signing those three
files is key work, done by the key holder with `tools/nonos_keys` and by
no build step. Until then, the capsule builds and is tested, but no
image carries it.

## Reading a report into matrix rows

`tools/hwmatrix/report.py` reads a `NONOS-HWREPORT 1` text into evidence
rows for the hardware matrix:

```text
python3 -m hwmatrix report FILE...     (from tools/)
```

It prints one tab-separated heading, then a row a `driver` line and a row
a PCI function no driver line names: the CPU family and model from leaf 1
(`06/9e`), the chip `vendor:device`, its class, the driver, `bound`,
`failed` or `none`, the reason, the census verdict, the build commit and
the image digest, `-` where the report has none. Each line is checked
whole against the grammar of its kind (`report_grammar.py`), as the Rust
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
`tools/hwmatrix/fixtures/`, among them a report with a MAC and one with a
serial in an unknown line, both refused; `matrix_fixture_tests.rs` in
`hwreport_proofs` runs the Rust parser over the same files and holds it
to the same answers, at the same line.

## Settled by the plan and the ABI

- **Signing.** The machine TPM signs through the attestation quote:
  `mk_attest_doc(challenge)`, with the challenge of the report as its 32 bytes, so
  the qualifying data of the quote covers every line of the report
  (`src/security/attest_doc/binding.rs`). No other TPM signing call exists,
  and none is needed.
- **The receipt format.** `abi/receipt_chain.md` is frozen. hwreport does
  not encode it yet: the fields of the receipt are gathered in `hwreport_seal`.
  Once hwreport uses the NRC codec, the bundle maps onto
  NRC v1, with the report as the results link and the quote as link 7.
- **Firmware vendor and version.** `capsule_acpi` writes one
  `[SMBIOS] maj.min vendor product, BIOS version (date), chassis` line at
  boot (`userland/capsule_acpi/src/smbios.rs`). hwreport reads it from
  `mk_log_tail`, under the AttestRead capability it already needs for the
  quote. This needs no new endpoint and no change to who `capsule_acpi`
  answers. That line never carries a serial number or the UUID.
- **Drivers.** One `driver <name> <vvvv:dddd> bound|failed <reason>` line
  for each PCI function the kernel names a driver for. The data is the boot
  log, read from `mk_log_tail` as the `[SMBIOS] ` line is: the
  `[HW] vvvv:dddd cc/ss driven by driver_<x>` line
  (`src/hardware/inventory/report_text.rs`), joined to the last line the
  spawn plan wrote for the prefix `DRIVER-<X>`: `capsule spawned` or
  `restarted after it ended` is bound; `[ERROR] DRIVER-<X>: <message>`
  (`src/userspace/init/capsule_boot/error.rs`) is failed, a refusal by
  policy as `spawn-refused` and a set-up failure as `init-failed`;
  `<why>, not spawned` is `no-device`, or `spawn-refused` when the person
  turned it off at setup; `ended again after` from the supervisor is
  `crashed`; a `[BRINGUP]` `ev=gave-up` is `timeout`, read for its `dev=`
  and `ev=` fields alone, never its time. The name is the lifecycle
  name of the driver without `driver_` (`virtio_blk`, `vmware_svga`), at most
  32 bytes of `[a-z0-9_.]`. A reason outside the fixed set is written
  `other`, so no text of a log reaches the line, and the parser refuses any
  other word. A driver whose lines have left the kept tail of the log gets
  no line, and the log does not say which instance of a driver took which
  function, so the line names the driver, not the instance
  (`userland/capsule_hwreport/src/pure/drivers.rs`).
- **What a log line may not carry.** Besides MACs, addresses, UUIDs and
  long hex or decimal runs, the scrub masks a base64 run of twenty or more
  bytes, drops a line that names a certificate, an endorsement or
  attestation key, or carries PEM armour, and drops a line holding eight or
  more bytes outside printable ASCII, as a DER certificate or a quote does.
  The scrub also masks clock times, ISO and slash-separated dates, and boot
  timing stamps. Lines naming uptime, time zone or locale are dropped.
  A name run into the next word is still the name: a capital before a
  small letter starts the next word (`SerialNumber`, `MACAddress`,
  `UUIDValue`), and a word starting with a long identity name (`serial`,
  `uuid`, `guid`, `hwaddr`, `macaddr`, `hostname`, `username`, `imei`,
  `iccid`, `bssid`) is dropped with its line, whatever follows, so a short
  value after it is never shown (`userland/nonos_hwreport/src/redact_words.rs`).
  The seeded sweeps plant all of these, with driver lines beside them, and
  find none in a report.
- **CPU features.** CPUID is unprivileged. The capsule reads leaves 0, 1, 7
  and 0x80000001 itself, and never leaf 3.
- **Selftest.** The capsule records the boot census (`mk_boot_census`) as
  `census` lines. The attack suite runs only in the selftest profile, and is
  judged on the host, so a receipt from a release image carries the census,
  not the attack suite.
- **Memory bandwidth.** It is measured in the memory of the capsule itself:
  `mem-read` and `mem-copy` over a buffer larger than the last-level cache,
  with the run count in the line. The figure is written rounded to two
  significant digits, a half rounded up (`bench::round`), and the parser
  refuses any other: an exact figure could tell one machine from another
  of the same model.
- **No date of a day.** The firmware line has its BIOS date cut to the
  year (`pure/smbios.rs` `year_only`) before the scrub sees it, so the
  report keeps the firmware generation and loses the day.
- **The image line.** The format has `image <64 hex>`, the BLAKE3 digest
  of the booted image as the kernel measures it, at most once in a
  report. That value is the same on every machine booting that image, so
  it names a release and identifies no machine. The capsule writes no
  such line yet: see open item 5.
- **Tide wave.** hwreport does not run the inference engine, so no
  `tide-wave` line is written. The kind stays in the fixed set for when it
  does. Its
  absence is not a zero.
- **The command.** No `nonos` dispatcher exists. `hwreport` is a first-party
  tool capsule that the Terminal runs on demand, as `recon-probe` is
  (`src/userspace/tool_capsules/registry.rs` `first_party_tools`).
- **The sending path.** `hwreport --send` seals the receipt and computes
  its send digest (`hwreport_seal::digest`). `MkSendConsentAsk` has the
  kernel show a six-digit code and the first eight bytes of the digest on the
  console alone; hwreport shows the same eight bytes and reads the code the
  person types, once (`MkSendConsentRedeem`). On a match it hands the
  receipt to `nonos.prove.fetch` as RECEIPT chunks. The carrier keeps only
  a sealed receipt, names it by the same digest, and, once the pinned relay
  and a Nym or Tor route are known good, asks the kernel for the approval
  itself (`MkSendConsentTake`, which needs Network, which hwreport does not
  hold). Without it the transfer fails `NOT_APPROVED`. It sends to
  `PUT /v1/receipt/<digest hex>` over `nonos_route_link` and refuses
  `Direct`. No relay is pinned, so today it answers `NO_RELAY`, hwreport
  says so in words, and no approval is spent.

## Open: these need the maintainers

1. **The yes of the person before a receipt leaves the machine.** Settled as a
   consent call on the trusted console path. Built in the kernel:
   `MkSendConsentAsk` arms a six-digit code for the digest of one receipt and the
   kernel writes it to the console alone, with the first eight of the digest
   bytes; `MkSendConsentRedeem` is one try at it, and a match approves that
   digest once (`src/security/send_consent`). Asks are throttled, which
   bounds a capsule guesses at the code: after a wrong code the next ask waits
   1 s, doubling each time to an hour, until an approval clears it, and a
   boot allows 64 asks that did not end in an approval (`src/security/consent_throttle.rs`;
   `kernel_proofs` `send_consent::throttle_tests` runs the loop of a
   million tries and finds 64 guesses over about 52 hours, a chance of
   64 in a million). Where the code
   is shown: the kernel writes it to the serial console only
   (`arch::console::write_byte`, the UART), not to the screen. A machine
   with no serial port, the HP laptop among them, shows nobody the code,
   so no receipt can be approved there; the send fails closed. Showing it
   on the screen needs a kernel-drawn line that no capsule can read back,
   which does not exist yet. The approval is the send
   path to take (`take`), those of never the caller. Built: the carrier takes it
   (see the sending path above). Open for the maintainers: where receipts are
   sent. `capsule_prove_fetch` `RELAY` is `None`, so nothing leaves.
2. **NVMe sequential read.** A benchmark of the disk needs raw reads from
   its driver. The disk drivers serve their medium only to the kernel and
   the installer (`userland/nonos_blk_wire` `medium_rule`). Adding a reader
   widens who can read the raw disk. Until it is decided, no `nvme-seq-read`
   line is written.
3. **TPM vendor.** Settled as a read-only TPM2_GetCapability, and
   nothing else. Built: `MkTpmVendor` (`MTPV`, AttestRead) answers the
   manufacturer, the four vendor-string words, the vendor TPM type and the
   two firmware-version words (`src/security/tpm/vendor.rs`). The report
   carries them as one `tpm` line, and a machine with no TPM has none.
4. **The path through Tor or Nym.** Built: a gated upload
   through `nonos.prove.fetch` over `nonos_route_link`, the kernel taking
   the approval of the person for the digest of the receipt (see the sending path).
   Still open before it runs on a machine: hwreport is not registered as a
   Terminal tool, so it has no manifest and no declared capabilities yet;
   it needs IPC to reach the carrier and AttestRead to quote and ask. The
   relay destination is the maintainers'.
5. **The digest of the booted image.** The kernel hashes its own file with
   BLAKE3 (`src/security/boot/slots/read.rs` `kernel_slot`), but hands it
   out only in `MkBootSlots`, which needs DeviceSecret from a capsule the
   vendor root proved (`src/syscall/microkernel/device_proof/gate.rs`), so
   that only nonos.prove reads it. The attestation document carries PCR 9,
   the admitted kernel as the TPM extended it, not the BLAKE3 digest, and
   MkProcStat has no such field. No call gives hwreport the digest without
   new kernel work, so the capsule writes no `image` line. A call that
   answers the kernel digest alone, without the slots and their paths,
   to any caller, is the decision this needs.
