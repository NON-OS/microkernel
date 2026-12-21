# nsh/1 host attestation: the boot chain

Step 5 of the client check of a host ([nsh-v1-attest.md](nsh-v1-attest.md)).

## Step 5: the boot chain

**Release.** PCR 9 names the admitted kernel and so picks the one accepted
release. A PCR 9 that is all zeros, or matches no release, is `pcr9`. PCR 8
(the measurement of the loader itself) must then be that of the release, and not all
zeros, else `pcr8` ([`userland/nsh_attest/src/steps/release.rs:25`](../../userland/nsh_attest/src/steps/release.rs#L25 "pcr")). A release carries its version,
PCR 8, PCR 9, the loader Authenticode digest, the `nsh.front` measurement and
its network stack, not a PCR 4 or PCR 14 value
([`userland/nsh_attest/src/policy/types.rs:29`](../../userland/nsh_attest/src/policy/types.rs#L29 "Release")).
It carries no rollback index: the document has none to compare, and the
loader enforces it against the TPM before the kernel can run
([`userland/nsh_attest/src/policy/types.rs:26`](../../userland/nsh_attest/src/policy/types.rs#L26 "rollback")).

**Replay.** The event log must parse ([nonosatt-v6.md](nonosatt-v6.md),
"The event log"), else `log`. PCRs 0, 1, 2, 4, 7 and 14 must each equal the
replay of the log, else `replay` ([`userland/nsh_attest/src/steps/log.rs:33`](../../userland/nsh_attest/src/steps/log.rs#L33 "REPLAYED_PCRS")). PCRs 8 and 9 are extended by the
loader outside the log and are held to the release instead
([`userland/nsh_attest/src/consts.rs:36`](../../userland/nsh_attest/src/consts.rs#L36 "REPLAYED_PCRS")).

- Every PCR starts at zero. Each extending event, in log order, sets
  `pcr = SHA-256(pcr || event SHA-256 digest)`. `EV_NO_ACTION` is logged
  and never extended ([`userland/nsh_attest/src/log/replay.rs:51`](../../userland/nsh_attest/src/log/replay.rs#L51 "EV_NO_ACTION")).
- The header must be PCR 0, `EV_NO_ACTION`, a 20-byte zero digest, and a
  body that is exactly a `TCG_EfiSpecIDEvent`: signature
  `Spec ID Event03\0`, version 2.0, `uintnSize` 1 or 2, at most 8 banks,
  each bank once with a digest size of 1 to 64, a 32-byte SHA-256 bank
  among them, then the vendor bytes and nothing after
  ([`userland/nsh_attest/src/log/header.rs:29`](../../userland/nsh_attest/src/log/header.rs#L29 "header"), [`userland/nsh_attest/src/log/header.rs:40`](../../userland/nsh_attest/src/log/header.rs#L40 "spec_id")).
- Every event carries exactly the declared banks, each once
  ([`userland/nsh_attest/src/log/event.rs:49`](../../userland/nsh_attest/src/log/event.rs#L49 "seen")).
- A PCR index must be below 24 ([`userland/nsh_attest/src/log/event.rs:38`](../../userland/nsh_attest/src/log/event.rs#L38 "PCRS")).
- A startup-locality event (`EV_NO_ACTION` whose body starts
  `StartupLocality\0`) is honoured once, in PCR 0, before any extend of
  PCR 0, with a 17-byte body naming locality 0, 3 or 4. PCR 0 then starts
  with its last byte set to that locality. Any other placement is refused
  ([`userland/nsh_attest/src/log/locality.rs:29`](../../userland/nsh_attest/src/log/locality.rs#L29 "startup_locality")).
- The caps are those of the loader
  ([`nonos-boot-measure/src/tcg/consts.rs:30`](../../nonos-boot-measure/src/tcg/consts.rs#L30 "MAX_EVENTS")): 1 048 576 bytes of log, 4096 events after the
  header, 65 536 bytes per event body
  ([`userland/nsh_attest/src/log/mod.rs:57`](../../userland/nsh_attest/src/log/mod.rs#L57 "MAX_EVENTS"), [`userland/nsh_attest/src/log/mod.rs:59`](../../userland/nsh_attest/src/log/mod.rs#L59 "MAX_EVENT_BODY")). A log over a cap is refused, never
  cut ([`userland/nsh_attest/src/log/replay.rs:36`](../../userland/nsh_attest/src/log/replay.rs#L36 "TooLarge")).

**PCR 4.** PCR 4 differs between machines, so it is pinned through the log
rather than to a release value:

- the replay of the log must equal the quoted PCR 4;
- PCR 4 may hold only `EV_NO_ACTION` (`0x00000003`), `EV_SEPARATOR`
  (`0x00000004`), `EV_EFI_ACTION` (`0x80000007`) and
  `EV_EFI_BOOT_SERVICES_APPLICATION` (`0x80000003`) events
  ([`userland/nsh_attest/src/log/pcr4.rs:33`](../../userland/nsh_attest/src/log/pcr4.rs#L33 "pcr4_event")). The TPM extends
  digests and never types, so any other type could hide a measurement;
- a separator or action must carry the SHA-256 of its own body;
- an event that breaks either of these two rules is refused as `log`;
- every application digest in PCR 4 must be the release loader or a boot
  application the machine enrolment lists (its boot manager, pinned and
  signed at enrolment), else `boot-application`
  ([`userland/nsh_attest/src/steps/log.rs:40`](../../userland/nsh_attest/src/steps/log.rs#L40 "BootApplication"));
- the loader must be present among them, else `loader`. Which application
  ran last is not enough: an earlier application could load the loader
  and never start it ([`userland/nsh_attest/src/steps/log.rs:42`](../../userland/nsh_attest/src/steps/log.rs#L42 "loader")).

**PCR 14.** PCR 14 holds the events of the kernel itself, after those of the firmware:
one per distinct admitted capsule ([nonosatt-v6.md](nonosatt-v6.md), "PCR 14").

- An event in PCR 14, or of type `0x4E4F4E01`, must be both, with a
  65-byte body whose SHA-256 is the digest of the event, a kind of 1 to 4, and
  the digest of the path-only tag as its verifier exactly when its kind is 2.
  Else `log` ([`userland/nsh_attest/src/log/pcr14.rs:34`](../../userland/nsh_attest/src/log/pcr14.rs#L34 "capsule")).
- A release host must have admitted at least one capsule, else `pcr14`
  ([`userland/nsh_attest/src/steps/capsules.rs:29`](../../userland/nsh_attest/src/steps/capsules.rs#L29 "is_empty")).
- Every capsule must be kind 1 (vendor proof). The first that is not is
  named: `path-only` (kind 2), `developer` (kind 3), `local-build` (kind 4)
  ([`userland/nsh_attest/src/log/admitted.rs:33`](../../userland/nsh_attest/src/log/admitted.rs#L33 "from_kind"), [`userland/nsh_attest/src/steps/capsules.rs:32`](../../userland/nsh_attest/src/steps/capsules.rs#L32 "find")).

**Firmware PCRs.** PCRs 0, 1, 2 and 7 must be the values the enrolment
certificate fixed, in that order. The first that differs is named `pcr0`,
`pcr1`, `pcr2` or `pcr7` ([`userland/nsh_attest/src/steps/firmware.rs:27`](../../userland/nsh_attest/src/steps/firmware.rs#L27 "ENROLLED_PCRS"), [`userland/nsh_attest/src/refusal_name.rs:54`](../../userland/nsh_attest/src/refusal_name.rs#L54 "Firmware")). A firmware update moves them, and means the
machine is enrolled again.
