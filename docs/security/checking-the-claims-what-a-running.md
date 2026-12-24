# Checking the security claims yourself: What a running machine shows about itself

Part of [Checking the security claims yourself](checking-the-claims.md).

## What a running machine shows about itself

The window named Proofs (`app.about`) opens on the proofs of this boot, one
line for each step and one for each fact about the machine now ([`userland/capsule_about/src/about/section.rs:28-43`](../../userland/capsule_about/src/about/section.rs#L28-L43 "SECTIONS")).
Each line has one of six states, and `Proven` alone is drawn in cyan
([`userland/capsule_about/src/about/data/proofs/judge/state.rs:21-34`](../../userland/capsule_about/src/about/data/proofs/judge/state.rs#L21-L34 "State")):

- `Proven`: a check in this boot covers it and passed.
- `Failed`: it was checked and did not hold.
- `NotChecked`: nothing checked it in this boot.
- `NotCovered`: a check ran and does not reach this far.
- `Stated`: the kernel says so and no evidence backs it.
- `Unread`: the kernel did not answer.

What each line rests on:

- Loader is proven only when a TPM measured the loader and the kernel found the
  measurement in the signed boot root. The loader hands that root over, and the
  kernel checks its signature with the key built into it. A match does not show
  that this loader started the kernel.
- Kernel signature and STARK proof are the record the loader handed over, which
  the kernel does not verify again. They count only when the TPM measured the
  loader that wrote them; otherwise the lines say `Loader says so` ([`userland/capsule_about/src/about/data/proofs/judge/chain.rs:78-92`](../../userland/capsule_about/src/about/data/proofs/judge/chain.rs#L78-L92 "unheard")).
  A kernel signed with a development key says `Development key`, and so do the
  kernel and the programs over it: the loader compares its keys with the ones
  published for a release and hands over which they are. Kernel is
  proven only when both are, and it fails when register 9 of the TPM does not
  hold the value this kernel gives ([`userland/capsule_about/src/about/data/proofs/judge/chain.rs:204-249`](../../userland/capsule_about/src/about/data/proofs/judge/chain.rs#L204-L249 "kernel")).
- Rollback is a pass only when the index of the kernel is not below a floor the
  TPM keeps, by the record the loader handed over ([`userland/capsule_about/src/about/data/proofs/judge/chain.rs:128-163`](../../userland/capsule_about/src/about/data/proofs/judge/chain.rs#L128-L163 "rollback")).
- Programs is a pass only when a proven kernel found every program that holds a
  capability in the signed release tree, none holds more than it was admitted
  with, and the list is whole ([`userland/capsule_about/src/about/data/proofs/judge/programs.rs:112-144`](../../userland/capsule_about/src/about/data/proofs/judge/programs.rs#L112-L144 "admission")).
  A program a person enrolled on this machine and one on the signature of its
  publisher are not in the release and are not a pass. No STARK proof covers a
  program.
- TPM document is asked for over 32 random bytes from the kernel and checked in
  the window by the rules an nsh client uses ([`userland/capsule_about/src/about/data/proofs/check/document.rs:40-73`](../../userland/capsule_about/src/about/data/proofs/check/document.rs#L40-L73 "check")).
  It counts for five minutes and for the list of programs it was signed over
  ([`userland/capsule_about/src/about/data/proofs/judge/signed.rs:100-103`](../../userland/capsule_about/src/about/data/proofs/judge/signed.rs#L100-L103 "current")). The window asks again
  before that, and an answer that settles nothing takes no good document away ([`userland/capsule_about/src/about/data/proofs/judge/signed.rs:91-96`](../../userland/capsule_about/src/about/data/proofs/judge/signed.rs#L91-L96 "after")).
- Network route needs a fresh report of the transport and a transport that is
  itself a pass ([`userland/capsule_about/src/about/data/proofs/judge/machine.rs:33-45`](../../userland/capsule_about/src/about/data/proofs/judge/machine.rs#L33-L45 "route")).
  It covers the default route alone. For Nym the gateway proved who it is, and
  the mixes are taken from the signed directory.
- Device memory is `Confined` only by a current document of the TPM, at the time
  it was signed. A document that says open stands however old it is, and a group
  that two devices share is not confined ([`userland/capsule_about/src/about/data/proofs/judge/machine.rs:119-146`](../../userland/capsule_about/src/about/data/proofs/judge/machine.rs#L119-L146 "memory_of")).
- Every line but the two records of the loader counts as proven only over a
  proven kernel ([`userland/capsule_about/src/about/data/proofs/judge/step.rs:93-99`](../../userland/capsule_about/src/about/data/proofs/judge/step.rs#L93-L99 "backed")).

`truth_tests` of the [proof crate](../overview/glossary-peer-list.md#proof-crate)
`attest_doc_proofs` holds every line in every state to a table of the word it
may say; a new state does not build until the table has a word for it. What the window shows is a report to the
person in front of it. To another person only the signed document counts, and
that is checked from another machine with `nsh`.

Who holds authority runs four rules against one read of the process table, and
each can fail (`live`, `userland/capsule_about/src/about/data/verify/scan.rs`,
and [`userland/capsule_about/src/about/data/proofs/judge/machine.rs:176-178`](../../userland/capsule_about/src/about/data/proofs/judge/machine.rs#L176-L178 "authority")):

- `No program that sees keys or secrets can log`: no live process holds
  `Debug` together with `InputSource`, `InputConsumer`, `Keyring` or
  `DeviceSecret` (`SECRETS`, `userland/capsule_about/src/about/data/verify/held_by.rs`).
- `Admin belongs to init alone`: no process holds `Admin` but `init` (`ADMIN_HOLDERS`,
  same file). `policy`, `acpi` and `power` hold `PolicyPush`, `AcpiOwner` and
  `PowerControl` in its place, and the installers hold none: their restart is
  asked of `power` (S-14).
- `Every admitted program shows what it holds`: no program that was admitted
  with a capability has an empty mask. A Linux guest was admitted with none and
  is not counted.
- `This window holds exactly what it declares`: the [capability
  word](../overview/glossary-boot-root-record.md#capability-word) About holds
  equals the mask it was built to ask for, with or without the optional
  `Debug` of a development image.

Until 0.9.3 these two read `no running capsule can write a log` and `only init
holds admin authority`, and both were false on every desktop: the kernel asks
`Admin` of reboot, shutdown, the policy push and every ACPI call, so the policy,
ACPI and power capsules and the installers hold it by their signed manifests; a
standard, qemu or dev image grants `Debug` to every capsule whose manifest asks
for it (`capsule-serial-debug`), and the Linux personality holds it on every
image (`LINUX_CAPS`, `src/userspace/capsule_linux/spawn.rs`). They now state
what holds, and a holder outside the named set is still a red. Off the dev
profile the kernel withholds `Debug` from any capsule that also holds
`InputSource`, `InputConsumer`, `Keyring` or `DeviceSecret`, whatever its
manifest offers (`unlogged`,
`src/kernel_core/process_spawn/capsule_spawn/runner/secret_log.rs`), so the
input drivers and the proof capsule write nothing to the console on a standard
image; `kernel_proofs` holds every manifest in the tree to that rule.

The `attest` service, `systems.nonos.attest`, listens on port 4444
(`CAPSULE_SERVICE_ENDPOINT`, [`userland/capsule_attest/Capsule.mk:8`](../../userland/capsule_attest/Capsule.mk#L8 "CAPSULE_SERVICE_ENDPOINT")) and answers
any capsule that holds `IPC`, the bit a service
[endpoint](../overview/glossary-dma-pool.md#endpoint) asks of senders by default
(`required_caps`,
[`src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs:121`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L121 "required_caps")).
`OP_PROOF_INVARIANTS` returns seven invariants, each with a verdict
(`INVARIANTS`, `userland/capsule_attest/src/state/invariants/table.rs`).
Three are checked against the live process table: `SECRETS NOT LOGGED`,
`PRIVACY MICROKERNEL` and `ADMIN IS NAMED`. `SECRETS NOT LOGGED` and `ADMIN IS
NAMED` count the same holders as the first two rules of the window, with the same list
of names; `exposure_proofs` holds the two readers to one rule. The other four, `NO TRACES`, `EPHEMERAL`, `NOT LINUX` and
`HYBRID-PQ SIGNATURES`, are settled where the service cannot look, and come back
unchecked, never as a pass (`NotAtRuntime`,
[`userland/capsule_attest/src/state/invariants/probe.rs:36-37`](../../userland/capsule_attest/src/state/invariants/probe.rs#L36-L37 "NotAtRuntime")). The service
holds `CoreExec`, `IPC`, `Memory` and `AttestRead` and nothing else
(`CAPSULE_REQUIRED_CAPS`, [`userland/capsule_attest/Capsule.mk:17`](../../userland/capsule_attest/Capsule.mk#L17 "CAPSULE_REQUIRED_CAPS")), and nothing
in a reply is signed. `OP_PROOF_BOOT` returns the time and a fixed bootloader
label, not the loader verdict (`bootloader`,
[`userland/capsule_attest/src/server/handlers/proof_boot.rs:28-29`](../../userland/capsule_attest/src/server/handlers/proof_boot.rs#L28-L29 "bootloader")). Its verdicts
are a report from the table of the kernel itself, not a proof to anyone else.
