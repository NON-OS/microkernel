# nsh/1 host attestation: the boot chain

Step 5 of the client check of a host ([nsh-v1-attest.md](nsh-v1-attest.md)).

## Step 5: the boot chain

**Release.** PCR 9 names the admitted kernel and so picks the one accepted
release. A PCR 9 that is all zeros, or matches no release, is `pcr9`. PCR 8
(the measurement of the loader itself) must then be that of the release, and not all
zeros, else `pcr8`. A release carries the loader Authenticode digest,
PCR 8, PCR 9 and the `nsh.front` measurement, not a PCR 4 or PCR 14 value.
It carries no rollback index: the document has none to compare, and the
loader enforces it against the TPM before PCR 9 can name the kernel.

**Replay.** The event log must parse ([nonosatt-v6.md](nonosatt-v6.md),
"The event log"), else `log`. PCRs 0, 1, 2, 4, 7 and 14 must each equal the
replay of the log, else `replay`. PCRs 8 and 9 are extended by NØNOS code
outside the log and are held to the release instead.

- Every PCR starts at zero. Each extending event, in log order, sets
  `pcr = SHA-256(pcr || event SHA-256 digest)`. `EV_NO_ACTION` is logged
  and never extended.
- The header must be PCR 0, `EV_NO_ACTION`, a 20-byte zero digest, and a
  body that is exactly a `TCG_EfiSpecIDEvent`: signature
  `Spec ID Event03\0`, version 2.0, `uintnSize` 1 or 2, at most 8 banks,
  each bank once with a digest size of 1 to 64, a 32-byte SHA-256 bank
  among them, then the vendor bytes and nothing after.
- Every event carries exactly the declared banks, each once.
- A PCR index must be below 24.
- A startup-locality event (`EV_NO_ACTION` whose body starts
  `StartupLocality\0`) is honoured once, in PCR 0, before any extend of
  PCR 0, with a 17-byte body naming locality 0, 3 or 4. PCR 0 then starts
  with its last byte set to that locality. Any other placement is refused.
- The caps are those of the loader: 1 048 576 bytes of log, 4096 events after the
  header, 65 536 bytes per event body. A log over a cap is refused, never
  cut.

**PCR 4.** PCR 4 differs between machines, so it is pinned through the log
rather than to a release value:

- the replay of the log must equal the quoted PCR 4;
- PCR 4 may hold only `EV_NO_ACTION` (`0x00000003`), `EV_SEPARATOR`
  (`0x00000004`), `EV_EFI_ACTION` (`0x80000007`) and
  `EV_EFI_BOOT_SERVICES_APPLICATION` (`0x80000003`) events. The TPM extends
  digests and never types, so any other type could hide a measurement;
- a separator or action must carry the SHA-256 of its own body;
- an event that breaks either of these two rules is refused as `log`;
- every application digest in PCR 4 must be the release loader or a boot
  application the machine enrolment lists (its boot manager, pinned and
  signed at enrolment), else `boot-application`;
- the loader must be present among them, else `loader`. Which application
  ran last is not enough: an earlier application could load the loader
  and never start it.

**PCR 14.** PCR 14 holds the events of the kernel itself, after those of the firmware:
one per distinct admitted capsule ([nonosatt-v6.md](nonosatt-v6.md), "PCR 14").

- An event in PCR 14, or of type `0x4E4F4E01`, must be both, with a
  65-byte body whose SHA-256 is the digest of the event, a kind of 1 to 4, and
  the digest of the path-only tag as its verifier exactly when its kind is 2.
  Else `log`.
- A release host must have admitted at least one capsule, else `pcr14`.
- Every capsule must be kind 1 (vendor proof). The first that is not is
  named: `path-only` (kind 2), `developer` (kind 3), `local-build` (kind 4).

**Firmware PCRs.** PCRs 0, 1, 2 and 7 must be the values the enrolment
certificate fixed, in that order. The first that differs is named `pcr0`,
`pcr1`, `pcr2` or `pcr7`. A firmware update moves them, and means the
machine is enrolled again.

Implemented in: `userland/nsh_attest/src/steps/release.rs`, `userland/nsh_attest/src/steps/log.rs`, `userland/nsh_attest/src/steps/capsules.rs`, `userland/nsh_attest/src/steps/firmware.rs`, `userland/nsh_attest/src/log/`.
