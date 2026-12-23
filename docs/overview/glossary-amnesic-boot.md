# Glossary: Amnesic boot

Part of [Glossary](glossary.md).

## Amnesic boot

<a id="amnesic"></a>A boot that keeps nothing on a disk. Every boot is amnesic until first-boot setup records the choice to install in the policy store `Persistent` field, labelled `Keep data across reboots`; until then the file store refuses every request to keep a file, and an image built with `install = false` has no setup, so it never keeps anything. Explained in [Design principles](design-principles-amnesic-by-default.md#amnesic-by-default). Code: [`userland/capsule_vfs/src/server/handlers/persist_gate.rs:32`](../../userland/capsule_vfs/src/server/handlers/persist_gate.rs#L32 "may_persist").


## App skeleton

The library every windowed app is built on, `nonos_app_skeleton`: an app
implements its `App` trait, with a manifest, an event handler and a painter, and
hands it to `run`, which opens the window, runs the frame loop, feeds it input,
follows the theme chosen in Settings and sets the display scale. At start it
waits for the compositor, the window manager and the input router, and nothing
else. Explained in [Building an
app](../userland/design-system/building-an-app.md). Code:
[`userland/app_skeleton/src/app/behavior.rs:22`](../../userland/app_skeleton/src/app/behavior.rs#L22 "App"),
[`userland/app_skeleton/src/runner/entry.rs:34`](../../userland/app_skeleton/src/runner/entry.rs#L34 "run").

## Application processor

Any CPU other than the boot CPU. On x86_64 the boot CPU starts each one in the
last stage of kernel init, with INIT and two STARTUP interrupts through a
real-mode trampoline at physical 0x8000. Explained in [Scheduler and
SMP](../kernel/scheduler-and-smp.md). Code: [`src/smp/init/ap_unit.rs:37`](../../src/smp/init/ap_unit.rs#L37 "start").

## Attestation

Evidence that what runs is what was enrolled. The loader checks the
trailer of the kernel before the jump, the kernel checks the loader against the boot-root
record, and the spawn gate checks every capsule trailer; the kernel records
each running capsule measurement and the authority whose tree proved it, which
a holder of `AttestRead` can read. The Proofs screen of About marks each part with a
tick when it holds, a cross when it is broken and a dash when it could not be
read, and never draws an unread part as a pass. Explained in [STARK
attestation](../security/stark-attestation-checks.md#who-checks-them). Code:
[`src/security/attest_registry/mod.rs:39`](../../src/security/attest_registry/mod.rs#L39 "authority_of"),
[`userland/capsule_about/src/about/data/proofs/session/mod.rs:24`](../../userland/capsule_about/src/about/data/proofs/session/mod.rs#L24 "verdict"),
[`userland/capsule_about/src/about/ui/screens/verify_mark.rs:33`](../../userland/capsule_about/src/about/ui/screens/verify_mark.rs#L33 "MARK").

## Attestation trailer

<a id="trailer"></a>The proof a capsule, the kernel or the loader carries that its measurement fills a slot of an enrolled tree: a Merkle path and a STARK proof of the same slot, in a v4 container with the magic `NATTV4`. For a capsule the measurement is the BLAKE3 hash of its ELF, bound to its manifest required capabilities, and an empty or refused trailer ends the spawn with `AttestationRejected`. The seal writes one for every capsule, the kernel and the loader; a development image trailers carry the path alone. Explained in [STARK attestation](../security/stark-attestation-trailers.md#the-trailer). Code: [`nonos-attest-path/src/v4/layout.rs:28`](../../nonos-attest-path/src/v4/layout.rs#L28 "MAGIC_V4"), [`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:26`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L26 "attest_gate").

## Baseline

A committed list or count of the known sites of something the tree should not
have, such as lint switches, stub admissions or architecture leaks. Its check
fails when a new site appears or the count grows, so a baseline may only shrink.
Explained in [Tests and
proofs](../contributing/tests-and-proofs-static-checks.md#static-checks). Code:
[`scripts/gate.py:58`](../../scripts/gate.py#L58 "run"), [`nonos-ci/check-baseline.sh:6`](../../nonos-ci/check-baseline.sh#L6 "set").

## Boot handoff

<a id="handoff"></a>What the loader gives the kernel at the jump. On x86_64 it is `BootHandoffV1`, magic 0x4E4F4E4F, version 3, which carries the memory map, the framebuffer, the ACPI pointer, the flags, the measurements, the attestation policy and results, and a random seed; flag bit 11 asks for the installer and bits 12 to 15 carry the boot profile. The shared kernel reads it wrapped in a `KernelHandoff`, which on aarch64 is built from the device tree instead. Explained in [Boot handoff](../kernel/boot-handoff.md). Code: [`src/boot/handoff/types/handoff.rs:29`](../../src/boot/handoff/types/handoff.rs#L29 "BootHandoffV1"), [`src/boot/handoff/kernel_handoff/arch.rs:24`](../../src/boot/handoff/kernel_handoff/arch.rs#L24 "ArchSpecificHandoff").

## Boot profile

<a id="boot-mode"></a>The posture chosen in the boot menu at each boot, also called the boot mode: Standard, Hardened, Safe Mode, Air-Gapped or Recovery. The loader passes it in handoff flag bits 12 to 15 and the kernel reads it as `BootProfile`, Standard when there is no handoff. Only Standard and Hardened let a network driver or service start. The other three take Network from every capsule; Safe Mode also starts no audio and no Hello demo, and Recovery skips setup. It is not the build profile: it can narrow what the image was built to do, never widen it. Explained in [Boot modes](../install/boot-modes.md). Code: [`src/boot/handoff/api/profile.rs:25`](../../src/boot/handoff/api/profile.rs#L25 "BootProfile"), [`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:35`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L35 "refused").

## Boot stop

The kernel controlled stop when a boot step cannot go on: a `[FATAL]` line
naming the step on the serial console, a NONOS BOOT STOPPED band on the panel
when a framebuffer is reachable, then a halt loop on the CPU that stopped.
Explained in [Panic and boot
stop](../kernel/panic-and-boot-stop.md#a-boot-step-fails). Code:
[`src/boot/stop.rs:28`](../../src/boot/stop.rs#L28 "stop").
