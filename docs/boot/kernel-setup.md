# Kernel setup

Kernel setup is the screen between the checks of the loader and the start of the kernel. It holds the choices one person makes for one machine: what is kept, which devices start, whether there is a network. It can make a boot stricter than the build, never looser.

## When it opens

1. The loader checks the kernel. Setup never opens on a kernel that did not pass ([`nonos-bootloader/src/entry/pipeline.rs:49`](../../nonos-bootloader/src/entry/pipeline.rs#L49 "choose")).
2. Setup opens by itself while no settings are saved, or when the saved ones are refused, and waits 10 seconds for a key ([`nonos-bootloader/src/setup/flow.rs:28`](../../nonos-bootloader/src/setup/flow.rs#L28 "OPEN_S")). Without one the boot goes on with the defaults, so a machine nobody is at always starts.
3. Later it opens when K is pressed in the boot menu or during the checks ([`nonos-bootloader/src/bootmenu/watch.rs:57`](../../nonos-bootloader/src/bootmenu/watch.rs#L57 "is_setup")). It then waits for the person.

A boot that times out saves nothing, so setup opens again on the next one. A `dev-qemu` loader never opens it by itself and starts with the network on ([`nonos-bootloader/src/setup/choose.rs:83`](../../nonos-bootloader/src/setup/choose.rs#L83 "by_itself")).

## Keys

| Key | On a serial line | What it does |
|---|---|---|
| Up, Down | `k`, `j` | move between options |
| Left, Right, Enter | `h`, `l`, Enter | change the value |
| Tab, Page Up, Page Down | Tab | move between sections |
| `u` | `u` | undo the last change |
| F10 | `s` | list the changes, then save and start |
| Esc | `q` | start without saving |

The same screen is written as lines to COM1, and to the text console of the firmware when there is no display ([`nonos-bootloader/src/setup/screen.rs:90`](../../nonos-bootloader/src/setup/screen.rs#L90 "lines")).

## What each choice changes

The defaults come first. The line under an option says what its chosen value does, never another one. Every line of the screen is in one table ([`nonos-bootloader/src/setup/table.rs:333`](../../nonos-bootloader/src/setup/table.rs#L333 "SECTIONS")).

| Choice | Values | What acts on it |
|---|---|---|
| Security policy | Standard, Hardened | the loader checks the kernel again under Hardened ([`nonos-bootloader/src/entry/pipeline.rs:51`](../../nonos-bootloader/src/entry/pipeline.rs#L51 "hardened")); the kernel refuses a machine with no IOMMU ([`src/memory/iommu/no_iommu.rs:41`](../../src/memory/iommu/no_iommu.rs#L41 "hardened_boot")) |
| DMA protection | On, Off | the variable the boot menu also sets ([`nonos-bootloader/src/boot_entry/vars.rs:121`](../../nonos-bootloader/src/boot_entry/vars.rs#L121 "write_dma_consent")) |
| What is kept | What you chose, Nothing | the kernel refuses to turn keeping on, so writes to a disk are refused until a restart ([`src/security/zerostate/keep.rs:43`](../../src/security/zerostate/keep.rs#L43 "keeps_nothing")) |
| USB disks, sound, camera, Bluetooth | On, Off | the kernel refuses to start the driver, whoever asks ([`src/kernel_core/process_spawn/capsule_spawn/runner/setup_refuse.rs:32`](../../src/kernel_core/process_spawn/capsule_spawn/runner/setup_refuse.rs#L32 "refused")) |
| Network | Off, Wired only, Wired and Wi-Fi | the same refusal, and no program holds a network right ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:62`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L62 "network_allowed")) |
| Processor cores | All, 1, 2, 4, 8 | how many cores the kernel starts on x86_64 ([`src/smp/init/ap_start.rs:61`](../../src/smp/init/ap_start.rs#L61 "cores")) |
| Resolution | Native, 1920 × 1080, 1280 × 720, 1024 × 768, 800 × 600 | the display mode, among those the firmware offers ([`nonos-bootloader/src/display/gop/change.rs:65`](../../nonos-bootloader/src/display/gop/change.rs#L65 "set")) |
| Large text, high contrast | Off, On | the look of the start screens ([`nonos-bootloader/src/boot_entry/look.rs:38`](../../nonos-bootloader/src/boot_entry/look.rs#L38 "write_look")) |
| Starts by itself, boot menu, menu waits | Standard, on a key, 10 s | the boot menu ([`nonos-bootloader/src/bootmenu/run.rs:50`](../../nonos-bootloader/src/bootmenu/run.rs#L50 "start_index")) |
| Kernel serial log | On, Off | lines stay in memory; a stop on an error is still written ([`src/sys/serial/core.rs:79`](../../src/sys/serial/core.rs#L79 "quiet")) |

With the network off the desktop hides the Browser and the Store ([`src/userspace/init/app_choice/profile.rs:38`](../../src/userspace/init/app_choice/profile.rs#L38 "unreachable")). The Recovery, Safe Mode and Air-Gapped entries have no network whatever is chosen here.

A new resolution asks to be kept, and goes back after 15 seconds without an answer ([`nonos-bootloader/src/setup/flow.rs:30`](../../nonos-bootloader/src/setup/flow.rs#L30 "MODE_S")).

## What is locked

The kernel signature, the kernel proof and its root are not options: they stand in white, with a cyan square when they held and an amber dash when they did not ([`nonos-bootloader/src/setup/facts.rs:53`](../../nonos-bootloader/src/setup/facts.rs#L53 "kind")). A locked option is dimmed and shows its value and the reason ([`nonos-bootloader/src/setup/machine.rs:87`](../../nonos-bootloader/src/setup/machine.rs#L87 "lock")).

- Kernel self-attestation, the rollback floor and the release keys are shown and never changed here.
- On a loader built for Hardened, or under the Hardened entry, the policy is fixed at Hardened.
- Hardened is offered only where the machine has Secure Boot, a TPM that measures and an IOMMU.
- DMA protection stays on where the firmware lists an IOMMU, under Hardened, and under Air-Gapped.

No serial number, network address or TPM key is shown on any line ([`nonos-bootloader/src/setup/facts.rs:41`](../../nonos-bootloader/src/setup/facts.rs#L41 "word")).

## How choices are kept

The record is one firmware variable, `NonosSetup`, that no running system can read or write ([`nonos-bootloader/src/setup/store.rs:31`](../../nonos-bootloader/src/setup/store.rs#L31 "NAME")). It carries a version, a save number, the choices and a tag ([`nonos-bootloader/src/setup/saved.rs:41`](../../nonos-bootloader/src/setup/saved.rs#L41 "BODY")).

With a TPM the tag is an HMAC under a key only that TPM can make, bound to PCR 7 and to PCR 12 at zero ([`nonos-bootloader/src/security/tpm_nv/settings_mac.rs:52`](../../nonos-bootloader/src/security/tpm_nv/settings_mac.rs#L52 "SELECTION")). The save number is an NV counter, so older settings put back are refused. Without a TPM the tag finds damage and nothing more.

Setup asks the TPM for one seal before it opens and says at the foot what a save will come to ([`nonos-bootloader/src/setup/saved.rs:230`](../../nonos-bootloader/src/setup/saved.rs#L230 "note")):

| At the foot | When | What a save does |
|---|---|---|
| Saved on this machine only | the TPM seals | keeps the choices, sealed |
| Saved, not sealed: no TPM | there is no TPM | keeps the choices with no seal |
| Not saved: no TPM seal | the TPM gives no seal | keeps no record; the choices hold for this start |

The list before a save says the same in full. DMA protection, large text and high contrast are variables of their own, kept in every case and never sealed.

A refused record gives the defaults. The reason is on the screen, in the Proofs section and on the serial line ([`nonos-bootloader/src/setup/saved.rs:69`](../../nonos-bootloader/src/setup/saved.rs#L69 "words")). When a refused record asks for Hardened, the boot stays Hardened until a person decides ([`nonos-bootloader/src/setup/early.rs:106`](../../nonos-bootloader/src/setup/early.rs#L106 "harden")).

The record is written before the counter moves, so power lost during a save leaves the old choices or the new ones ([`nonos-bootloader/src/setup/saved.rs:189`](../../nonos-bootloader/src/setup/saved.rs#L189 "save")). A save that fails is told on the screen, and the boot goes on.

## The hand-off and PCR 12

The kernel gets the choices as a module of 24 bytes ([`nonos-bootloader/src/handoff/types/setup.rs:31`](../../nonos-bootloader/src/handoff/types/setup.rs#L31 "SETUP_LEN")). It refuses another length, version or value, uses the defaults, and says so ([`src/boot/handoff/api/setup.rs:31`](../../src/boot/handoff/api/setup.rs#L31 "read_setup")).

On a machine with a TPM the loader extends PCR 12 with the record and the DMA setting on every boot, defaults included ([`nonos-bootloader/src/setup/measure.rs:46`](../../nonos-bootloader/src/setup/measure.rs#L46 "measure")). PCR 8 is not used: its value is the same on every machine of a release, and a remote checker compares it ([`userland/nsh_attest/src/steps/release.rs:28`](../../userland/nsh_attest/src/steps/release.rs#L28 "Pcr8")). PCR 12 is not in a quote, so a remote checker does not see the choices. After the extend the settings key cannot be made until the machine restarts ([`nonos-bootloader/src/security/tpm_nv/settings_lock.rs:78`](../../nonos-bootloader/src/security/tpm_nv/settings_lock.rs#L78 "close")).

## Limits

- Setup asks for no password. A person at the keyboard can change every choice that is not locked, as in the firmware setup.
- The first lines of the kernel are written to the serial port before it reads that the log is off.
- A TPM whose SHA-256 bank is off seals nothing, so no settings are saved there.
- A new Secure Boot policy changes PCR 7, and the saved settings are then refused once.

## Tests

The model, the locks, the timeouts and both records are tested on the host from the loader source (`nonos-bootloader/boot_proofs/src/setup_tests`), the seal on a software TPM (`userland/tpm_enroll_proofs`), and what the kernel refuses in `userland/recovery_proofs`. Each rule has a mutant that a test must catch (`verification/host_mutants/kernel-setup.json`), and `setup_records` fuzzes the two parsers. On 2026-12-23 the eight sections were booted in QEMU without KVM, with OVMF, a software TPM and a stand-in kernel: two choices were changed and saved, and the next boot read them back as sealed to the machine. Not booted: a machine with Secure Boot on, where Hardened can be chosen, a real TPM, and the full NØNOS kernel acting on the choices.

## See also

- [Boot modes](../install/boot-modes.md)
- [Measured boot and the TPM](../security/measured-boot-and-tpm.md)
