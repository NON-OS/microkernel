# Kernel setup

Kernel setup is the screen between the checks of the loader and the start of the kernel. It holds the choices one person makes for one machine: what is kept, which devices start, whether there is a network. It can make a boot stricter than the build, never looser.

## When it opens

1. The loader checks the kernel. Setup never opens on a kernel that did not pass ([`nonos-bootloader/src/entry/pipeline.rs:51`](../../nonos-bootloader/src/entry/pipeline.rs#L51 "choose")).
2. Setup opens by itself while no settings are saved, or when the saved ones are refused, and waits 10 seconds for a key ([`nonos-bootloader/src/setup/flow.rs:34`](../../nonos-bootloader/src/setup/flow.rs#L34 "OPEN_S")). Without one the boot goes on with the defaults, so a machine nobody is at always starts. A visit to the boot menu that only switched DMA protection does not count as saved settings.
3. Later it opens when K is pressed in the boot menu or during the checks ([`nonos-bootloader/src/bootmenu/watch.rs:57`](../../nonos-bootloader/src/bootmenu/watch.rs#L57 "is_setup")). It then waits for the person.

A boot that times out saves nothing, so setup opens again on the next one. A `dev-qemu` loader never opens it by itself ([`nonos-bootloader/src/setup/choose.rs:87`](../../nonos-bootloader/src/setup/choose.rs#L87 "by_itself")), and while no settings are saved it starts with the network on ([`nonos-bootloader/src/setup/start.rs:31-32`](../../nonos-bootloader/src/setup/start.rs#L31-L32 "NETWORK_ON")).

## Keys

| Key | On a serial line | What it does |
|---|---|---|
| Up, Down | `k`, `j` | move between options |
| Left, Right, Enter | `h`, `l`, Enter | change the value |
| Tab, Page Up, Page Down | Tab | move between sections |
| `u` | `u` | undo the last change |
| F10 | `s` | list the changes, then save and start |
| Esc | `q` | start without saving |

Enter and F10 confirm a page only after 0.7 seconds without a key, and what was typed before the page came up is dropped, so a held key saves nothing ([`nonos-bootloader/src/setup/flow.rs:32`](../../nonos-bootloader/src/setup/flow.rs#L32 "SETTLE_MS")). The waits count real time ([`nonos-bootloader/src/display/boot/ledger/passed.rs:32`](../../nonos-bootloader/src/display/boot/ledger/passed.rs#L32 "more")).

The same screen is written as lines to COM1, and to the text console of the firmware when there is no display ([`nonos-bootloader/src/setup/screen.rs:90`](../../nonos-bootloader/src/setup/screen.rs#L90 "lines")).

## What each choice changes

The defaults come first. The line under an option says what its chosen value does, never another one. Every line of the screen is in one table ([`nonos-bootloader/src/setup/table.rs:336`](../../nonos-bootloader/src/setup/table.rs#L336 "SECTIONS")).

| Choice | Values | What acts on it |
|---|---|---|
| Security policy | Standard, Hardened | the loader checks the kernel again under Hardened ([`nonos-bootloader/src/entry/pipeline.rs:53`](../../nonos-bootloader/src/entry/pipeline.rs#L53 "hardened")); the kernel refuses a machine with no IOMMU ([`src/memory/iommu/no_iommu.rs:41`](../../src/memory/iommu/no_iommu.rs#L41 "hardened_boot")) |
| DMA protection | On, Off | a flag to the kernel, which honours Off only while no IOMMU is in use ([`nonos-bootloader/src/handoff/exit/gather.rs:56`](../../nonos-bootloader/src/handoff/exit/gather.rs#L56 "dma_consent")); the boot menu switches the same choice ([`nonos-bootloader/src/setup/early.rs:95`](../../nonos-bootloader/src/setup/early.rs#L95 "switch_dma")) |
| What is kept | What you chose, Nothing | the kernel refuses every write to a disk until a restart, erases too ([`src/security/zerostate/keep.rs:71`](../../src/security/zerostate/keep.rs#L71 "keeps_nothing")), and starts neither installer ([`src/kernel_core/process_spawn/capsule_spawn/runner/setup_refuse.rs:29`](../../src/kernel_core/process_spawn/capsule_spawn/runner/setup_refuse.rs#L29 "INSTALLERS")) |
| USB disks, sound, camera, Bluetooth | On, Off | the kernel refuses to start the driver, whoever asks ([`src/kernel_core/process_spawn/capsule_spawn/runner/setup_refuse.rs:34`](../../src/kernel_core/process_spawn/capsule_spawn/runner/setup_refuse.rs#L34 "refused")) |
| Network | Off, Wired only, Wired and Wi-Fi | the same refusal, and no program holds a network right ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:62`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L62 "network_allowed")) |
| Processor cores | All, 1, 2, 4, 8 | how many cores the kernel starts on x86_64 ([`src/smp/init/ap_start.rs:61`](../../src/smp/init/ap_start.rs#L61 "cores")) |
| Resolution | Native, 1920 × 1080, 1280 × 720, 1024 × 768, 800 × 600 | the display mode, among those the firmware offers ([`nonos-bootloader/src/display/gop/change.rs:65`](../../nonos-bootloader/src/display/gop/change.rs#L65 "set")) |
| Large text, high contrast | Off, On | the look of the start screens ([`nonos-bootloader/src/boot_entry/look.rs:38`](../../nonos-bootloader/src/boot_entry/look.rs#L38 "write_look")) |
| Starts by itself, boot menu, menu waits | Standard, on a key, 10 s | the boot menu ([`nonos-bootloader/src/bootmenu/run.rs:52`](../../nonos-bootloader/src/bootmenu/run.rs#L52 "start_index")) |
| Kernel serial log | On, Off | lines stay in memory; a stop on an error and a confirmation code are still written ([`src/sys/serial/core.rs:84`](../../src/sys/serial/core.rs#L84 "quiet")) |

The Install entry of the boot menu writes to the disk a person names, so keeping nothing waits for the next start there, and both screens say so ([`nonos-bootloader/src/setup/machine.rs:117`](../../nonos-bootloader/src/setup/machine.rs#L117 "installing")). In any other boot the dock and first-boot setup say why the installer is off.

With the network off the desktop hides the Browser and the Store ([`src/userspace/init/app_choice/profile.rs:38`](../../src/userspace/init/app_choice/profile.rs#L38 "unreachable")). The Recovery, Safe Mode and Air-Gapped entries have no network whatever is chosen here.

A new resolution asks to be kept, and goes back after 15 seconds without an answer ([`nonos-bootloader/src/setup/flow.rs:36`](../../nonos-bootloader/src/setup/flow.rs#L36 "MODE_S")).

## What is locked

The kernel signature, the kernel proof and its root are not options: they stand in white, with a cyan square when they held and an amber dash when they did not. A development loader checks the path to the root and no STARK: there the proof reads "Path only, no STARK", with the dash, the same verdict the loading screen and the boot log give ([`nonos-bootloader/src/setup/facts.rs:65`](../../nonos-bootloader/src/setup/facts.rs#L65 "kind")). A locked option is dimmed and shows its value and the reason ([`nonos-bootloader/src/setup/machine.rs:95`](../../nonos-bootloader/src/setup/machine.rs#L95 "lock")).

- Kernel self-attestation, the rollback floor and the release keys are shown and never changed here.
- On a loader built for Hardened, or under the Hardened entry, the policy is fixed at Hardened.
- Hardened is offered only where the machine has Secure Boot, a TPM that measures and an IOMMU, and where that TPM keeps the rollback floor. A TPM with no floor yet gets one on a Standard start of a release that approves the machine; until then the loader refuses Hardened ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:65`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L65 "needs a TPM")).
- DMA protection stays on under Hardened, also when only the saved policy asks for it, and under Air-Gapped.

Beside an IOMMU the line is not locked, because the kernel can find the IOMMU unusable and then needs the answer of a person. It reads "Off if the IOMMU cannot be used".

A saved Hardened policy holds for the Standard entry too. The menu then marks Standard as ready only where Hardened would start, and a refusal says to press K in the boot menu ([`nonos-bootloader/src/display/boot/refusal/policy.rs:29`](../../nonos-bootloader/src/display/boot/refusal/policy.rs#L29 "SAVED_POLICY")). A TPM that lost its floor, as after a clear, is one of those cases, and it is named at the entry and on the refusal. Standard chosen in setup counts from the next start when this one was already checked as Hardened.

No serial number, network address or TPM key is shown on any line ([`nonos-bootloader/src/setup/facts.rs:42`](../../nonos-bootloader/src/setup/facts.rs#L42 "word")).

## How choices are kept

The record is one firmware variable, `NonosSetup`, that no running system can read or write ([`nonos-bootloader/src/setup/store.rs:32`](../../nonos-bootloader/src/setup/store.rs#L32 "NAME")). It carries a version, a save number, the choices with DMA protection, and a tag ([`nonos-bootloader/src/setup/saved.rs:45`](../../nonos-bootloader/src/setup/saved.rs#L45 "BODY")).

With a TPM the tag is an HMAC under a key only that TPM can make, bound to PCR 7 and to PCR 12 at zero ([`nonos-bootloader/src/security/tpm_nv/settings_mac.rs:52`](../../nonos-bootloader/src/security/tpm_nv/settings_mac.rs#L52 "SELECTION")). The save number is an NV counter, so older settings put back are refused. Without a TPM the tag finds damage and nothing more.

Setup asks the TPM for one seal before it opens and says at the foot what a save will come to ([`nonos-bootloader/src/setup/saved.rs:270`](../../nonos-bootloader/src/setup/saved.rs#L270 "note")):

| At the foot | When | What a save does |
|---|---|---|
| Saves stay on this machine | the TPM seals | keeps the choices, sealed |
| No TPM: saves not sealed | there is no TPM | keeps the choices with no seal |
| Saves last this start only | the TPM gives no seal | keeps no record; the choices hold for this start |

The list before a save says the same in full. Large text and high contrast are in a variable of their own, kept in every case and never sealed. An earlier loader kept DMA protection in one too, `NonosDmaConsent`; it moves into the record once and is deleted ([`nonos-bootloader/src/setup/early.rs:78`](../../nonos-bootloader/src/setup/early.rs#L78 "move_old_consent")).

A refused record gives the defaults. The reason is on the screen, in the Proofs section and on the serial line ([`nonos-bootloader/src/setup/saved.rs:90`](../../nonos-bootloader/src/setup/saved.rs#L90 "words")). When a refused record asks for Hardened, the boot stays Hardened until a person decides ([`nonos-bootloader/src/setup/early.rs:153`](../../nonos-bootloader/src/setup/early.rs#L153 "harden")).

The TPM also keeps a mark that settings were saved once ([`nonos-bootloader/src/security/tpm_nv/settings_mark.rs:41`](../../nonos-bootloader/src/security/tpm_nv/settings_mark.rs#L41 "MARK")). With the mark and no record, setup says that the saved settings are missing and opens by itself. Where the TPM cannot keep the mark, or there is none, the Proofs section reads "None found" and not "None yet".

The record is written before the counter moves, so power lost during a save leaves the old choices or the new ones ([`nonos-bootloader/src/setup/saved.rs:226`](../../nonos-bootloader/src/setup/saved.rs#L226 "save")). A save that fails is told on the screen, and the boot goes on.

## The hand-off and PCR 12

The kernel gets the choices as a module of 24 bytes ([`nonos-bootloader/src/handoff/types/setup.rs:31`](../../nonos-bootloader/src/handoff/types/setup.rs#L31 "SETUP_LEN")). It refuses another length, version or value, uses the defaults, and says so ([`src/boot/handoff/api/setup.rs:31`](../../src/boot/handoff/api/setup.rs#L31 "read_setup")).

On a machine with a TPM the loader extends PCR 12 with the record and the DMA setting on every boot, defaults included ([`nonos-bootloader/src/setup/measure.rs:46`](../../nonos-bootloader/src/setup/measure.rs#L46 "measure")). PCR 8 is not used: its value is the same on every machine of a release, and a remote checker compares it ([`userland/nsh_attest/src/steps/release.rs:28`](../../userland/nsh_attest/src/steps/release.rs#L28 "Pcr8")). PCR 12 is not in a quote, so a remote checker does not see the choices. After the extend the settings key cannot be made until the machine restarts ([`nonos-bootloader/src/security/tpm_nv/settings_lock.rs:80`](../../nonos-bootloader/src/security/tpm_nv/settings_lock.rs#L80 "close")).

## Limits

- Setup asks for no password. A person at the keyboard can change every choice that is not locked, as in the firmware setup.
- The first lines of the kernel are written to the serial port before it reads that the log is off.
- A TPM whose SHA-256 bank is off seals nothing, so no settings are saved there.
- A new Secure Boot policy changes PCR 7, and the saved settings are then refused once.
- With Secure Boot off the firmware starts any loader. Another program started there finds PCR 7 as it was and PCR 12 at zero, so it can read the settings, make the seal and save others in the name of this loader. The seal then holds against a changed variable and against the running system, not against a person who starts other software on the machine.
- A deleted record is noticed only through the mark in the TPM. A TPM whose owner was sealed before this loader first ran takes no mark, clearing the TPM takes it away, and without a TPM there is none. A deleted Hardened policy is then reported, not restored.
- Keeping nothing binds NØNOS. A program started from another disk, or the firmware, can still write.

## Tests

The model, the locks, the timeouts and both records are tested on the host from the loader source (`nonos-bootloader/boot_proofs/src/setup_tests`), the seal on a software TPM (`userland/tpm_enroll_proofs`), and what the kernel refuses in `userland/recovery_proofs`. Each rule has a mutant that a test must catch (`verification/host_mutants/kernel-setup.json`), and `setup_records` fuzzes the two parsers. On 2026-12-23 the eight sections were booted in QEMU without KVM, with OVMF, a software TPM and a stand-in kernel. With Secure Boot on, under the sample keys of the OVMF package, Hardened was saved, the kernel was checked again and started, and the next Standard start was checked as Hardened. With the TPM emptied that start was refused, and K brought Standard back. Not booted: a real machine with a real TPM, and the full NØNOS kernel acting on the choices.

## See also

- [Boot modes](../install/boot-modes.md)
- [Measured boot and the TPM](../security/measured-boot-and-tpm.md)
