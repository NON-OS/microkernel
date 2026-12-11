# Threat model: In scope

Part of [Threat model](threat-model.md).

## In scope

- A capsule, an app or a Linux program that tries to reach past its capability
  word.
- A device that tries DMA outside its capsule grants, where a VT-d unit in
  service covers it.
- An observer on the network path, for connections made under Nym or Tor.
- Someone who reads the disk of a machine that is off.
- A capsule changed after it was signed and enrolled.
- A kernel changed after it was signed and enrolled, a loader changed after it
  was enrolled that still hands the kernel the TPM event log, and an older
  signed kernel put back on a machine whose TPM holds the rollback floor.

## Out of scope

- Firmware, a CPU or a TPM that lies. These are the assumptions above.
- An older signed kernel on a machine with no TPM, where every entry but
  Hardened and Air-Gapped boots with rollback protection off
  (`Floor::Unprotected` in
  [`nonos-bootloader/src/boot/crypto/rollback/floor.rs:63-69`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L63-L69 "Unprotected")), or on one whose
  TPM was cleared, which starts the floor again at 0.
- A changed loader on a machine with no TPM, or one that hands the kernel no TCG
  log: the kernel check of it then rests on the word of the loader itself (`decide` in
  [`src/security/boot/loader_check/run.rs:34-55`](../../src/security/boot/loader_check/run.rs#L34-L55 "decide")).
- A whole image sealed with other keys, booted with Secure Boot off. Booting
  with Secure Boot on is not tested in this release.
- Physical access to a running machine, including bus, JTAG and cold-boot
  attacks.
- DMA and interrupts from a device on a kernel built with the development
  opt-ins `nonos-dev-unconfined-dma` or `nonos-dev-unremapped-interrupts`:
  without them a claim no unit in service can confine and remap is refused, and
  a release build refuses both.
- DMA from a device firmware reserved memory for (an RMRR or IVMD range), into
  that range while no driver has claimed it, and from a device with no PCI
  requester id, which gets no domain (`pci_address` in
  `src/hardware/broker/confine/table.rs`).
- Interrupts a device behind a PCIe-to-PCI bridge raises under the
  requester id of the bridge, which are refused rather than remapped.
- What sites learn from what the person sends them, everything under Direct, and
  each model download the person takes direct. Each of these shows this
  address of the machine to the far end. A Linux package from a mirror on the local
  network is fetched directly too (`offline` in
  [`userland/capsule_linux/src/linux/install/route_read/offline.rs:25-30`](../../userland/capsule_linux/src/linux/install/route_read/offline.rs#L25-L30 "offline")).
- Seeing that NONOS runs Nym and Tor. Both anonymity transports start on
  every boot that starts the network stack, whatever the choice (`spawn_nym` and
  `spawn_anon` in [`src/userspace/init/spawn_plan/network/spawn.rs:28-40`](../../src/userspace/init/spawn_plan/network/spawn.rs#L28-L40 "spawn_anon")).
  net.nym reaches for a gateway from its serve loop while idle (`_start` in
  [`userland/capsule_net_nym/src/main.rs:52-67`](../../userland/capsule_net_nym/src/main.rs#L52-L67 "_start")), and net.anon fetches its
  directory, opens a link to a guard and builds a circuit while idle (`idle` in
  [`userland/capsule_net_anon/src/server/idle.rs:44-52`](../../userland/capsule_net_anon/src/server/idle.rs#L44-L52 "idle")).
- Serial output on an image built from any profile but `hardened` and
  `airgapped`. Capsules may write diagnostics to the [serial
  console](glossary-rollback-index.md#serial-console) there; only those two profiles take that
  out (`debugFeatures` in [`tools/nix/config.nix:76-108`](../../tools/nix/config.nix#L76-L108 "debugFeatures")).
- A `dev` image, which promises nothing ([`tools/nix/config.nix:150-157`](../../tools/nix/config.nix#L150-L157 "dev")).
- Timing and cache side channels between capsules, which can run at the same
  moment on cores that share a cache, since the kernel schedules on every core.
  At each syscall entry the kernel fills the return stack buffer and sets IBRS
  where the CPU has it (`kernel_entry` in
  [`src/arch/x86_64/syscall/manager/entry.rs:36-38`](../../src/arch/x86_64/syscall/manager/entry.rs#L36-L38 "kernel_entry")). It also works out at boot
  what the CPU is exposed to and which mitigations are on, but writes that
  report through the structured log, which nothing initialises in this release,
  so it is never printed (`vulnerabilities` and `mitigations` in
  [`src/security/hardening/spectre_mitigations/report.rs:33-44`](../../src/security/hardening/spectre_mitigations/report.rs#L33-L44 "mitigations")). This model
  claims nothing beyond that.
- A kernel panic. It halts every CPU without the ZeroState wipe (`panic` in
  [`src/boot/panic/handler.rs:61-75`](../../src/boot/panic/handler.rs#L61-L75 "panic")).
