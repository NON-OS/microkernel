# `nonos hwreport`: what the plan and the ABI settle

The questions the hardware plan and the ABI already answer.

## Settled by the plan and the ABI

- **Signing.** The machine TPM signs through the attestation quote:
  `mk_attest_doc(challenge)`, with the challenge of the report as its 32 bytes, so
  the qualifying data of the quote covers every line of the report
  ([`src/security/attest_doc/binding.rs:60`](../../src/security/attest_doc/binding.rs#L60 "qualifying_data")). No other TPM signing call exists,
  and none is needed.
- **The receipt format.** [`abi/receipt_chain.md`](../../abi/receipt_chain.md) is frozen. hwreport does
  not encode it yet: the fields of the receipt are gathered in `hwreport_seal`
([`bundle.rs:46`](../../userland/hwreport_seal/src/bundle.rs#L46 "write")).
  Once hwreport uses the NRC codec, the bundle maps onto
  NRC v1, with the report as the results link and the quote as link 7.
- **Firmware vendor and version.** `capsule_acpi` writes one
  `[SMBIOS] maj.min vendor product, BIOS version (date), chassis` line at
  boot ([`userland/capsule_acpi/src/smbios.rs:37`](../../userland/capsule_acpi/src/smbios.rs#L37 "Line")). hwreport reads it from
  `mk_log_tail`, under the AttestRead capability it already needs for the
  quote. This needs no new endpoint and no change to who `capsule_acpi`
  answers. That line never carries a serial number or the UUID.
- **Drivers.** One `driver <name> <vvvv:dddd> bound|failed <reason>` line
  for each PCI function the kernel names a driver for. The data is the boot
  log, read from `mk_log_tail` as the `[SMBIOS] ` line is: the
  `[HW] vvvv:dddd cc/ss driven by driver_<x>` line
  ([`src/hardware/inventory/report_text.rs:52`](../../src/hardware/inventory/report_text.rs#L52 "Driver")), joined to the last line the
  spawn plan wrote for the prefix `DRIVER-<X>`: `capsule spawned` or
  `restarted after it ended` is bound; `[ERROR] DRIVER-<X>: <message>`
  ([`src/userspace/init/capsule_boot/error.rs:25`](../../src/userspace/init/capsule_boot/error.rs#L25 "message")) is failed, a refusal by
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
  ([`userland/capsule_hwreport/src/pure/drivers.rs:113`](../../userland/capsule_hwreport/src/pure/drivers.rs#L113 "each")).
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
  value after it is never shown ([`userland/nonos_hwreport/src/redact_words.rs:95`](../../userland/nonos_hwreport/src/redact_words.rs#L95 "names_private")).
  The seeded sweeps plant all of these, with driver lines beside them, and
  find none in a report.
- **CPU features.** CPUID is unprivileged. The capsule reads leaves 0, 1, 7
  and 0x80000001 itself, and never leaf 3 ([`read/cpu.rs:17`](../../userland/capsule_hwreport/src/read/cpu.rs#L17 "CPUID")).
- **Selftest.** The capsule records the boot census (`mk_boot_census`, [`read/kernel.rs:45`](../../userland/capsule_hwreport/src/read/kernel.rs#L45 "mk_boot_census")) as
  `census` lines. The attack suite runs only in the selftest profile, and is
  judged on the host, so a receipt from a release image carries the census,
  not the attack suite.
- **Memory bandwidth.** It is measured in the memory of the capsule itself:
  `mem-read` and `mem-copy` over a buffer larger than the last-level cache,
  with the run count in the line. The figure is written rounded to two
  significant digits, a half rounded up (`bench::round`, [`bench.rs:54`](../../userland/nonos_hwreport/src/bench.rs#L54 "round")), and the parser
  refuses any other: an exact figure could tell one machine from another
  of the same model.
- **No date of a day.** The firmware line has its BIOS date cut to the
  year (`year_only`, [`pure/smbios.rs:47`](../../userland/capsule_hwreport/src/pure/smbios.rs#L47 "year_only")) before the scrub sees it, so the
  report keeps the firmware generation and loses the day.
- **The image line.** The format has `image <64 hex>` ([`parse_line.rs:71`](../../userland/nonos_hwreport/src/parse_line.rs#L71 "strip_prefix")), the BLAKE3 digest
  of the booted image as the kernel measures it, at most once in a
  report. That value is the same on every machine booting that image, so
  it names a release and identifies no machine. The capsule writes no
  such line yet: see open item 5.
- **Tide wave.** hwreport does not run the inference engine, so no
  `tide-wave` line is written. The kind stays in the fixed set ([`bench.rs:35`](../../userland/nonos_hwreport/src/bench.rs#L35 "tide-wave")) for when it
  does. Its
  absence is not a zero.
- **The command.** No `nonos` dispatcher exists. `hwreport` is a first-party
  tool capsule that the Terminal runs on demand, as `recon-probe` is
  ([`first_party_tools`](../../src/userspace/tool_capsules/first_party.rs#L18 "first_party_tools")).
- **The sending path.** `hwreport --send` seals the receipt and computes
  its send digest (`hwreport_seal::digest`, [`digest.rs:26`](../../userland/hwreport_seal/src/digest.rs#L26 "digest")). `MkSendConsentAsk` ([`send.rs:35`](../../userland/capsule_hwreport/src/send.rs#L35 "mk_send_consent_ask")) has the
  kernel show a six-digit code ([`console.rs:29`](../../src/security/send_consent/console.rs#L29 "MODULUS")) and the first eight bytes of the digest on the
  console alone; hwreport shows the same eight bytes and reads the code the
  person types, once (`MkSendConsentRedeem`, [`send.rs:47`](../../userland/capsule_hwreport/src/send.rs#L47 "mk_send_consent_redeem")). On a match it hands the
  receipt to `nonos.prove.fetch` as RECEIPT chunks. The carrier keeps only
  a sealed receipt, names it by the same digest, and, once the pinned relay
  and a Nym or Tor route are known good, asks the kernel for the approval
  itself (`MkSendConsentTake`, which needs Network, [`src/syscall/contract/cap_table/mk.rs:82`](../../src/syscall/contract/cap_table/mk.rs#L82 "MkSendConsentTake"), which hwreport does not
  hold). Without it the transfer fails `NOT_APPROVED`. It sends to
  `PUT /v1/receipt/<digest hex>` ([`desk/http.rs:35`](../../userland/capsule_prove_fetch/src/desk/http.rs#L35 "format")) over `nonos_route_link` and refuses
  `Direct` ([`userland/capsule_prove_fetch/src/carry.rs:57`](../../userland/capsule_prove_fetch/src/carry.rs#L57 "Direct")). No relay is pinned, so today it answers `NO_RELAY` ([`userland/capsule_prove_fetch/src/carry.rs:52`](../../userland/capsule_prove_fetch/src/carry.rs#L52 "NO_RELAY")), hwreport
  says so in words, and no approval is spent.
