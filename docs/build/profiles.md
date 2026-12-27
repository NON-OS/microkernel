# Profiles

Pick the kind of image to build here: the fourteen build profiles, the keys of `nonos.toml`, the rules that refuse a weaker image, and how a build profile differs from a boot mode.

## Choose a profile

[nonos.toml](../../nonos.toml) is the configuration of the one build, and every key in it is optional. `nix build` builds what it says; `nix build .#<profile>` builds another [build profile](../overview/glossary-boot-root-record.md#build-profile) with the rest of the file unchanged (`profile`, `nonos.toml:1-17`).

```
make profiles
make build PROFILE=airgapped
nix build .#core
```

Not tested in this release.

`make profiles` prints, for each profile, what it is, who it is for, its privacy posture and its [loader policy](../overview/glossary-linux-personality.md#loader-policy) (`describe`, [`tools/nix/config.nix:413-422`](../../tools/nix/config.nix#L413-L422 "describe")).

## The profiles

| profile | kernel features it starts from | loader policy | takes out | for |
|---|---|---|---|---|
| `standard`, [`tools/nix/config.nix:110-117`](../../tools/nix/config.nix#L110-L117 "standard") | `microkernel-full-gui`, `nonos-server` | `standard` | `capsule-serial-debug`, `nonos-capsule-proof-io` | the machine of a person, every day; it carries the nsh/1 host, which serves no one on a machine with no TPM or no enrolment |
| `server`, [`tools/nix/config.nix:118-125`](../../tools/nix/config.nix#L118-L125 "server") | `microkernel-full-gui`, `nonos-server` | `standard` | `capsule-serial-debug`, `nonos-capsule-proof-io` | a machine with a TPM its operator logs in to over nsh: nsh.front serves on TCP 2222 over the Direct route, and nsh.attest holds the host keys the machine makes at its first boot ([nsh-server-runbook.md](../nsh/nsh-server-runbook.md)) |
| `hardened`, [`tools/nix/config.nix:126-133`](../../tools/nix/config.nix#L126-L133 "hardened") | `microkernel-full-gui` | `production` | `capsule-serial-debug`, `nonos-capsule-proof-io` | a machine that may be seized or tampered with |
| `airgapped`, [`tools/nix/config.nix:134-141`](../../tools/nix/config.nix#L134-L141 "airgapped") | `microkernel-full-gui` | `production` | `capsule-serial-debug`, `nonos-capsule-proof-io` and every network feature | keys and documents that must never touch a network |
| `qemu`, [`tools/nix/config.nix:142-149`](../../tools/nix/config.nix#L142-L149 "qemu") | `microkernel-desktop-gui`, `microkernel-setup-wizard` | `standard-qemu` | nothing | trying NONOS in a virtual machine, and the CI boot smoke test; not an image to install on a computer |
| `dev`, [`tools/nix/config.nix:150-157`](../../tools/nix/config.nix#L150-L157 "dev") | the qemu set, `nonos-dev-attest` and `nonos-capsule-drives` | `dev-qemu` | nothing | working on NONOS itself |
| `selftest`, [`tools/nix/config.nix:158-165`](../../tools/nix/config.nix#L158-L165 "selftest") | the dev set, `nonos-capsule-attack` and `nonos-capsule-nox-settle`, which its settle-escape attack asks | `dev-qemu` | nothing | the self-test: a capsule that tries what an attacker would at boot ([self-test.md](../security/self-test.md)) |
| `gauntlet`, [`tools/nix/config.nix:168-175`](../../tools/nix/config.nix#L168-L175 "gauntlet") | `microkernel-desktop-gui`, `nonos-dev-attest` and `nonos-agentproof`, with no first-boot setup | `dev-qemu` | nothing | the AgentProof Gauntlet: its apps start at boot, and the headless Terminal of a job runs one agent in a box and exits ([gauntlet.md](../agentproof/gauntlet.md)) |
| `lab`, [`tools/nix/config.nix:176-189`](../../tools/nix/config.nix#L176-L189 "lab") | `microkernel-desktop-gui`, `nonos-dev-attest`, `nonos-capsule-net-raw`, `nonos-capsule-lab-probe` and `nonos-capsule-attack` | `dev-qemu` | nothing | raw sockets on a separate lab segment: net.raw sends hand-built packets on a second card, the lab card, and reads every frame it hears, for programs holding RawNetInject or RawNetCapture. The profile starts from the lab `nonos-qemu --lab` gives it (card at `00:10.0`, address `10.9.0.15`, network `10.9.0.0/24`), and `nonos.toml` names another under `[lab]`: `nic`, the lab card PCI location; `addr`, its own address; `nets`, the networks it may send to. No other profile may name one, and the build refuses the lab under any other loader ([frame-path.md](../drivers/ethernet/frame-path.md)) |
| `city`, [`tools/nix/config.nix:183-191`](../../tools/nix/config.nix#L183-L191 "loader") | `microkernel-desktop-gui`, `nonos-dev-attest`, `nonos-capsule-city` and `nonos-capsule-linux-box`, with no first-boot setup | `dev-qemu` | nothing | the City on a booted image, started at boot. A development capsule until the release signer enrols it ([capsule_city](../../userland/capsule_city/README.md)) |
| `records`, [`tools/nix/config.nix:199-209`](../../tools/nix/config.nix#L199-L209 "records") | the standard set as its development twin resolves it (`nonos-dev-attest`), `nonos-capsule-records` and `nonos-launch-trace` | `dev-qemu` | what `standard` takes out but `capsule-serial-debug` and `nonos-capsule-proof-io` | the platform records ([records.md](../platform/records.md)): the standard image development twin plus `capsule_records` and the launch trace, which times the Terminal `linux true` from spawn to exit, and nothing else, so its enabled features are those of `standard-dev`, `nonos-capsule-records` and `nonos-launch-trace` (`tools/nix/profiles.json`). Init starts the probe after the network stack, whatever first-boot setup is doing, and `tools/nonos-records` boots it and reads its figures. No other profile names the feature ([capsule_records](../../userland/capsule_records/README.md)) |
| `nox`, [`tools/nix/config.nix:212-220`](../../tools/nix/config.nix#L212-L220 "nox") | `microkernel-desktop-gui`, `nonos-dev-attest` and `nonos-capsule-nox-probe`, with no first-boot setup | `dev-qemu` | nothing | booted-image evidence of the NOX rows: the probe asks nox_settle to read each contract of the NOX set on the local test chain of the boot lane, and the results go to the serial line |
| `recon-lab`, [`tools/nix/config.nix:212-221`](../../tools/nix/config.nix#L212-L221 "recon-lab") | `microkernel-desktop-gui`, `nonos-dev-attest` and `nonos-recon-probe-lab`, with no first-boot setup | `dev-qemu` | nothing | the lab run of the recon probe: init runs the probe once at boot against an HTTP server on the QEMU host, with the scope, signature and test trust root a development vfs seeds, and `ci-recon-lab` checks it reached the server ([capsule_recon_probe](../../userland/capsule_recon_probe/README.md)) |
| `core`, [`tools/nix/config.nix:231-238`](../../tools/nix/config.nix#L231-L238 "core") | `microkernel-capsules` | `standard-qemu` | `nonos-capsule-proof-io` | kernel work and the smallest image that boots |

`microkernel-full-gui`, the set `make` builds by default, is the desktop with every production hardware driver [capsule](../overview/glossary-boot-root-record.md#capsule), the market and first-boot setup (`Cargo.toml:627-646`). `microkernel-capsules`, the set of the `core` profile, is the core kernel with three capsules embedded: proof I/O, the RAM file system and the keyring (`Cargo.toml:251-257`). The profile takes the first one out, because its one output is a line on the serial console.

`capsule-serial-debug` lets service capsules write to the [serial console](../overview/glossary-rollback-index.md#serial-console), which no release image allows: `standard`, `hardened` and `airgapped` take it out, and only `qemu`, `dev`, `selftest`, `gauntlet`, `records` and a profile development twin keep it (`debugFeatures`, [`tools/nix/config.nix:76-78`](../../tools/nix/config.nix#L76-L78 "debugFeatures")). The network features the airgapped profile removes are everything that reaches a network: the drivers, the stack, and the programs whose only job is to go online, such as the browser, the market and the model fetcher (`networkFeatures`, [`tools/nix/config.nix:50-63`](../../tools/nix/config.nix#L50-L63 "networkFeatures")).

The description of the profile says the `production` loader refuses to start without [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) and a [TPM](../overview/glossary-stark-proof.md#tpm) to measure into (`privacy`, [`tools/nix/config.nix:113-120`](../../tools/nix/config.nix#L113-L120 "privacy")). The build only selects that policy, by building the loader with the cargo feature of the same name (`cargo`, [`tools/nix/image.nix:328`](../../tools/nix/image.nix#L328 "cargo")); the refusal itself is in the loader verification code and is not checked on this page.

## The keys of `nonos.toml`

| key | default | what it does |
|---|---|---|
| `profile` | `standard` | the kind of image (`profile`, [`nonos.toml:23`](../../nonos.toml#L23 "profile")) |
| `dev` | `false` | builds the profile development twin, with path-only attestation and the `dev-qemu` loader, under the name `<profile>-dev`; `nonos.toml` does not list this key (`dev`, [`tools/nix/config.nix:247-251`](../../tools/nix/config.nix#L247-L251 "false")) |
| `smp` | `true` | brings up every CPU the firmware enables, through the `nonos-smp` feature; no profile turns it off, and with `false` the kernel runs on the boot CPU alone (`smp`, [`nonos.toml:26-27`](../../nonos.toml#L26-L27 "smp")) |
| `install` | `true` | keeps first-boot setup and the installer; `false` takes both out (`install`, `nonos.toml:22-25`) |
| `rollback_index` | `1` | the [rollback index](../overview/glossary-rollback-index.md#rollback-index) bound into the signed kernel (`rollback_index`, [`nonos.toml:35-37`](../../nonos.toml#L35-L37 "rollback_index")) |
| `features` | none | extra kernel features, checked against `Cargo.toml` (`features`, [`nonos.toml:38-39`](../../nonos.toml#L38-L39 "features")) |
| `loader` | that of the profile | a stricter loader policy than that of the profile itself (`loader`, [`nonos.toml:40-42`](../../nonos.toml#L40-L42 "loader")) |
| `linux_packages` | `mirror.nonos.software:80` | the package mirror, as `name:port`, that the in-tree Linux tools the image does not carry install from; empty, the image lists none and has no such mirror (`linux_packages`, [`nonos.toml:50-54`](../../nonos.toml#L50-L54 "linux_packages")) |
| `store.linux`, `store.media` | `true`, `true` | whether the [package store](../overview/glossary-linux-personality.md#package-store) carries the Linux tools and the Qwen runner, and the sample media, a test pattern and two tones (`store`, [`nonos.toml:62-65`](../../nonos.toml#L62-L65 "store")) |

The defaults live in the flake as well, and a key the flake does not know fails the evaluation (`defaults`, [`tools/nix/config.nix:232-246`](../../tools/nix/config.nix#L232-L246 "defaults")).

`nonos.toml` states that every boot is amnesic: nothing is kept unless the person chooses to install in first-boot setup. With `install = false` the image has no first-boot setup and no installer, so no boot of it can keep anything or write a disk (`install`, `nonos.toml:22-25`). Such a build takes the name suffix `-live`, and a development twin takes `-dev` (`name`, [`tools/nix/config.nix:249`](../../tools/nix/config.nix#L249 "install")).

## How a profile resolves

The flake turns a profile into kernel features in one place (`resolve`, [`tools/nix/config.nix:259-315`](../../tools/nix/config.nix#L259-L315 "resolve")):

1. Start from the profile `kernel` features.
2. Add `nonos-smp` when `smp` is true, and the extra `features`.
3. Add `nonos-dev-attest` for a development twin, and `nonos-release` when the loader is not `dev-qemu`.
4. Take out everything the profile drops, and with `install = false` the setup and installer features too, replacing any feature that would bring one back by its own members.

The features come from `Cargo.toml`, never from a hand list, so what a profile takes out is not in the kernel binary at all (`kernelFeatures`, [`tools/nix/config.nix:15`](../../tools/nix/config.nix#L15 "kernelFeatures")).

## The floors

A profile sets floors, not defaults. A `nonos.toml` that asks a profile for less fails to evaluate, before anything builds, with a message that starts with `nonos.toml:` (`assertMsg`, [`tools/nix/config.nix:292-311`](../../tools/nix/config.nix#L292-L311 "assertMsg")). It fails when:

- a key is unknown, or a feature is not in `Cargo.toml`;
- a feature the profile takes out comes back in through another feature;
- the loader is weaker than that of the profile, in the order `dev-qemu`, `standard-qemu`, `standard`, `production` (`loaders`, [`tools/nix/config.nix:106`](../../tools/nix/config.nix#L106 "loaders")), unless `dev` is true;
- `rollback_index` is not an integer of at least 1, or `linux_packages` is not empty or a host name with an optional `:port`;
- `nonos-dev-attest`, which admits capsules without their [STARK proof](../overview/glossary-stark-proof.md#stark-proof), the wallet test vectors, or the capsule of the attack suite, would reach an image whose loader is not `dev-qemu`;
- `nonos-capsule-nsh-front` or `nonos-capsule-nsh-attest` would reach an image that carries neither `nonos-server` (the `standard` and `server` profiles) nor a development twin; the kernel refuses the same at compile time (`src/lib.rs`, `make check-nsh-release-refused`).

For example, this `nonos.toml` fails with `nonos.toml: profile hardened needs at least loader production, not standard` (`level`, [`tools/nix/config.nix:107`](../../tools/nix/config.nix#L107 "level")):

```
profile = "hardened"
loader = "standard"
```

When a feature the kernel tests by name pulls back something the profile takes out, the flake still evaluates, but the kernel refuses to build and says which features are tangled and that the profile builds only with `install = false` (`blocked`, [`tools/nix/config.nix:403-407`](../../tools/nix/config.nix#L403-L407 "blocked"), `refuse`, [`tools/nix/image.nix:123-133`](../../tools/nix/image.nix#L123-L133 "refuse")).

The `kernel-profile-<profile>` checks type-check the kernel with exactly each profile features (`profileChecks`, [`tools/nix/checks.nix:260-284`](../../tools/nix/checks.nix#L260-L284 "profileChecks")), and the build receipt reads the kernel bytes to confirm that no capsule a profile takes out is inside it (`enforcement`, `tools/nonos-receipt:103-126`).

## The image capability ceiling

Each build writes the OR of the [capability ceilings](../overview/glossary-boot-root-record.md#capability-ceiling) of the capsules its profile ships into the trust policy the kernel embeds (`ceilingOf`, [`tools/nix/image.nix:88-93`](../../tools/nix/image.nix#L88-L93 "ceilingOf")), and the kernel bakes that value in (`BAKED`, [`src/security/image_ceiling/value.rs:26-28`](../../src/security/image_ceiling/value.rs#L26-L28 "BAKED")). A build with `make` does the same for the capsules its feature set names: `tools/nonos-own-image ceiling` writes the value to `target/image_capability_ceiling.bin`, and `NONOS_IMAGE_CEILING` hands it to the kernel build in place of the sealed file; a release build refuses that override. On 2026-12-20 the ceiling is enforced. Capsule spawn refuses a capsule whose install capabilities go past it, logs `[CEILING] refused`, the capsule name and the bits the image forbids, and fails the spawn with `ImageCeiling` ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:70-75`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L70-L75 "ImageCeiling"), [`src/security/image_ceiling/admits.rs:41-47`](../../src/security/image_ceiling/admits.rs#L41-L47 "report")). The install check answers `EACCES` for such a capsule before it says the capsule would verify ([`src/syscall/microkernel/capsule_verify/verify.rs:84-88`](../../src/syscall/microkernel/capsule_verify/verify.rs#L84-L88 "gate")). The ceiling also clips the capabilities a capsule may later be granted ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:78`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L78 "envelope")). [Capabilities](../kernel/capabilities.md) describes the bits.

## Build profiles and boot modes

A build profile decides what an image can ever do. A [boot mode](../overview/glossary-amnesic-boot.md#boot-mode) is chosen in the boot menu at each boot and narrows it further: Standard, Hardened, Safe Mode, Air-Gapped or Recovery (`BootProfile`, [`src/boot/handoff/api/profile.rs:25-43`](../../src/boot/handoff/api/profile.rs#L25-L43 "BootProfile")). A kernel started with no handoff from the loader runs Standard (`boot_profile`, [`src/boot/handoff/api/profile.rs:60-63`](../../src/boot/handoff/api/profile.rs#L60-L63 "boot_profile")).

| boot mode | network | what the kernel does differently |
|---|---|---|
| Standard | yes | nothing |
| Hardened | yes | nothing beyond reporting the mode to programs, as it does for every mode (`BOOT_PROFILE_HARDENED`, [`src/syscall/microkernel/procstat_boot.rs:30`](../../src/syscall/microkernel/procstat_boot.rs#L30 "BOOT_PROFILE_HARDENED")) |
| Safe Mode | no | starts no audio driver and no optional app |
| Air-Gapped | no | starts no network driver or network service |
| Recovery | no | goes straight to its desktop; setup does not run |

Only Standard and Hardened let a network driver or service start (`network`, [`src/boot/handoff/api/profile.rs:44-47`](../../src/boot/handoff/api/profile.rs#L44-L47 "network")). Safe Mode is the one `minimal` mode (`minimal`, [`src/boot/handoff/api/profile.rs:50-53`](../../src/boot/handoff/api/profile.rs#L50-L53 "minimal")), and Recovery the one that `skips_setup` (`skips_setup`, [`src/boot/handoff/api/profile.rs:55-58`](../../src/boot/handoff/api/profile.rs#L55-L58 "skips_setup")). An airgapped build has no network code to start in any boot mode. [Boot modes](../install/boot-modes.md) describes the menu.

## The configurator of the `mk/` targets

`tools/nonos-config`, which `make nonos-mk-menuconfig` opens, writes `.nonos-config` for `make image` and `make nonos-mk-from-config` (`FROM_CONFIG_FEATURES`, [`mk/20-build.mk:1442-1468`](../../mk/20-build.mk#L1442-L1468 "FROM_CONFIG_FEATURES")). It does not read `nonos.toml`, and the flake does not read `.nonos-config`.

## See also

- [Make targets](make-targets.md)
- [The seal](seal.md)
- [Boot modes](../install/boot-modes.md)
- [Rollback protection](../security/rollback-protection.md)
- [What NONOS protects against](../security/protections-and-limits.md)
