# Boot modes: what each entry changes

What the loader requires and what the kernel starts for each entry of the [boot menu](boot-modes.md), how the chosen mode reaches the kernel, and the development boot the menu leaves out. The code behind each line is on [Where this comes from](boot-modes-sources.md).

## What each entry changes

| Entry | What the loader requires | What the kernel starts | First-boot setup |
|---|---|---|---|
| Standard | a signed kernel (Ed25519 and ML-DSA-65), its STARK attestation, the rollback check, a hardware RNG | everything the image carries | runs, unless the disk keeps the answers of setup, as an installed disk does |
| Hardened | Standard, plus Secure Boot with PK and db, and a TPM 2.0 | the same as Standard | the same as Standard |
| Safe Mode | the same as Standard | no network driver or service, no audio driver or service (playback or microphone), no optional app | the same as Standard |
| Air-Gapped | Standard, plus a TPM whose rollback floor it can read | no network driver or service; Browser and Marketplace stay off | the same as Standard |
| Recovery | the same as Standard | no network; a Terminal opens, with Files and the Editor | skipped |
| `Install NØNOS` | the same as Standard, raised to the build floor | the same as Standard, then the installer | runs, starting on Install; when the disk keeps the answers of setup, the installer opens at once |
| DMA protection | nothing: the entry switches a setting and boots nothing | nothing | does not run |
| Shut down | nothing | nothing: the machine powers off | does not run |

On the loader side, every entry that boots except Hardened makes the same checks, which its detail in the text menu lists, `ED25519 · ML-DSA-65 · STARK · ROLLBACK · RNG` ([entries.rs](../../nonos-bootloader/src/bootmenu/entries.rs#L73 "STD")). Hardened lists `STANDARD + SECURE BOOT · PK · DB · TPM 2.0` ([entries.rs](../../nonos-bootloader/src/bootmenu/entries.rs#L52 "STANDARD")). The menu can raise the image build floor and never lower it ([`nonos-bootloader/src/bootmenu/ready.rs:29`](../../nonos-bootloader/src/bootmenu/ready.rs#L29 "policy_of")), so on a `hardened` or `airgapped` image every entry needs [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) and a [TPM](../overview/glossary-stark-proof.md#tpm). These lines say what each entry asks for. The signature, Secure Boot and RNG checks themselves run in the loader verification code, which these pages do not describe; see [Boot chain and signatures](../security/boot-chain-and-signatures.md) for what is known of them.

Hardened and Air-Gapped are the two modes that need a TPM ([requires_tpm](../../nonos-bootloader/src/menu/types/mode.rs#L57 "requires_tpm")), because it holds the [rollback floor](../overview/glossary-peer-list.md#rollback-floor). The menu does not list the TPM under Air-Gapped, but the loader stops an Air-Gapped boot that cannot read the floor ([`nonos-bootloader/src/boot/crypto/rollback/floor.rs:62`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L62 "Refuse")), with the reason `Air-Gapped needs a TPM: its rollback floor keeps an older signed kernel from booting`. On every entry, a TPM floor above the kernel signed rollback index stops the boot.

On the kernel side, Hardened changes nothing: the kernel treats it as Standard for the network and the apps. The other modes change what starts:

- On Safe Mode, Air-Gapped and Recovery boots the [spawn gate](../overview/glossary-rollback-index.md#spawn-gate) refuses every network driver, every `net.` service and the model fetcher. Safe Mode also refuses every audio driver, playback and capture alike (`driver.hda0`, `driver.ac97_0`, `driver.usb_audio0`, `driver.usb_mic0`), `audio.server` and `app.hello` ([profile_refuse.rs](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L24 "NOT_SAFE")).
- On those three boots every program that does start loses the Network [capability](../overview/glossary-boot-root-record.md#capability), so none can bring a network up later ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:65`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L65 "Network")).
- Each refusal goes to the kernel log as `[PROFILE] <mode>: not started: <name>` ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:36`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L36 "PROFILE")).
- Init keeps apps off by mode: every optional app on Safe Mode, the Browser and the Marketplace on Air-Gapped, and everything but Files and the Editor on Recovery, beside the Terminal and Settings every boot has ([`src/userspace/init/app_choice/profile.rs:37`](../../src/userspace/init/app_choice/profile.rs#L37 "withheld")).
- Recovery skips first-boot setup and opens a Terminal once the desktop is up ([wizard_plan.rs](../../src/userspace/init/spawn_plan/wizard_plan.rs#L30 "skips_setup")).

`Install NØNOS` boots the same verified kernel as Standard and asks it to install. The loader sets [handoff](../overview/glossary-amnesic-boot.md#handoff) bit 11, the install request ([constants.rs](../../nonos-bootloader/src/handoff/types/constants.rs#L37 "INSTALL_REQUESTED")), and no mode bit, since the entry resolves to Standard. Setup then opens with Install chosen on its Mode step, and the installer takes the whole screen when setup ends. See [Install to disk](install-to-disk.md).

## How the kernel learns the mode

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
  entry[menu entry] --> flag[handoff flag]
  flag --> prof[BootProfile]
  prof --> gate[spawn gate]
  prof --> apps[app choice]
  prof --> setup[setup or Terminal]
  prof --> stat[process stat header]
```

The chosen entry travels to the kernel as one bit of the handoff flags: bit 12 for Hardened, 13 for Safe Mode, 14 for Air-Gapped and 15 for Recovery ([constants.rs](../../src/boot/handoff/types/constants.rs#L55 "PROFILE_HARDENED")), and none for Standard or Install. The kernel reads them into one `BootProfile`, checking Recovery first, then Safe Mode, Air-Gapped and Hardened, and a kernel started with no handoff runs Standard ([boot_profile](../../src/boot/handoff/api/profile.rs#L60 "boot_profile")).

The spawn gate, the app choice and the setup plan above all ask that profile. Programs read the mode from the process stat header, bits `BOOT_PROFILE_HARDENED` to `BOOT_PROFILE_RECOVERY` ([procstat_header.rs](../../src/syscall/microkernel/procstat_header.rs#L68 "BOOT_PROFILE_HARDENED")). The splash of the Terminal shows it, for example `NONOS, Recovery boot: no network` ([fetch_boot.rs](../../userland/capsule_terminal/src/paint/fetch_boot.rs#L17 "os_line")).

## Development boots

The menu has no development entry, on purpose. A loader built with the development [policy](../overview/glossary-linux-personality.md#loader-policy), which only the `dev` profile and the development twins use, looks for F12 three times, 50 ms apart, as it starts ([dev_check.rs](../../nonos-bootloader/src/menu/dev_check.rs#L20 "check_dev_key_held")). With F12 held and Secure Boot off it skips the menu and boots in Development mode, whose description reads `Unsigned kernel allowed; the STARK of the kernel is still required`. With Secure Boot on it prints `[SECURITY] F12 dev mode blocked: Secure Boot is enabled` and shows the menu. A Development boot also takes a kernel whose rollback index is below the TPM floor. A `--release` seal refuses a profile that uses the development loader ([`tools/nonos_seal/__main__.py:51`](../../tools/nonos_seal/__main__.py#L51 "release")).

## See also

- [Boot modes](boot-modes.md)
- [Where this comes from](boot-modes-sources.md)
- [Boot handoff](../kernel/boot-handoff.md)
