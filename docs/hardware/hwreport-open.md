# `nonos hwreport`: open questions

The parts that need a decision of the maintainers before they can be built.

## Open: these need the maintainers

1. **The yes of the person before a receipt leaves the machine.** Settled as a
   consent call on the trusted console path. Built in the kernel:
   `MkSendConsentAsk` arms a six-digit code for the digest of one receipt and the
   kernel writes it to the console alone, with the first eight of the digest
   bytes; `MkSendConsentRedeem` is one try at it, and a match approves that
   digest once ([`send_consent/console.rs:49-74`](../../src/security/send_consent/console.rs#L49-L74 "ask")). Asks are throttled, which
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
   path to take (`take`, [`src/security/send_consent/console.rs:94`](../../src/security/send_consent/console.rs#L94 "take")), those of never the caller. Built: the carrier takes it
   (see the sending path above). Open for the maintainers: where receipts are
   sent. `capsule_prove_fetch` `RELAY` is `None` ([`desk/relay.rs:23`](../../userland/capsule_prove_fetch/src/desk/relay.rs#L23 "RELAY")), so nothing leaves.
2. **NVMe sequential read.** A benchmark of the disk needs raw reads from
   its driver. The disk drivers serve their medium only to the kernel and
   the installer ([`nonos_blk_wire medium_rule`](../../userland/nonos_blk_wire/src/lib.rs#L37 "medium_rule")). Adding a reader
   widens who can read the raw disk. Until it is decided, no `nvme-seq-read`
   line is written.
3. **TPM vendor.** Settled as a read-only TPM2_GetCapability, and
   nothing else. Built: `MkTpmVendor` (`MTPV`, [`mk4.rs:71`](../../src/syscall/abi/registry/mk4.rs#L71 "MTPV"); AttestRead) answers the
   manufacturer, the four vendor-string words, the vendor TPM type and the
   two firmware-version words ([`src/security/tpm/vendor.rs:36`](../../src/security/tpm/vendor.rs#L36 "vendor")). The report
   carries them as one `tpm` line, and a machine with no TPM has none.
4. **The path through Tor or Nym.** Built: a gated upload
   through `nonos.prove.fetch` over `nonos_route_link`, the kernel taking
   the approval of the person for the digest of the receipt (see the sending path).
   Still open before it runs on a machine: hwreport is not registered as a
   Terminal tool, so it has no manifest and no declared capabilities yet;
   it needs IPC to reach the carrier and AttestRead to quote and ask. The
   relay destination is the maintainers'.
5. **The digest of the booted image.** The kernel hashes its own file with
   BLAKE3 ([`slots/read.rs:60-63`](../../src/security/boot/slots/read.rs#L60-L63 "kernel_slot")), but hands it
   out only in `MkBootSlots`, which needs DeviceSecret from a capsule the
   vendor root proved ([`src/syscall/microkernel/device_proof/gate.rs:28`](../../src/syscall/microkernel/device_proof/gate.rs#L28 "device_secret_caller")), so
   that only nonos.prove reads it. The attestation document carries PCR 9,
   the admitted kernel as the TPM extended it, not the BLAKE3 digest, and
   MkProcStat has no such field. No call gives hwreport the digest without
   new kernel work, so the capsule writes no `image` line. A call that
   answers the kernel digest alone, without the slots and their paths,
   to any caller, is the decision this needs.
