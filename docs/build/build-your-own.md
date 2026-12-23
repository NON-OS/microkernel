# Build your own NONOS

From a fresh clone to an image of your own choosing: which capsules and drivers it carries, whether capsules are attested, and the machine it boots on. Every step names the file that does it. Counts are of this tree on 2026-12-22.

There are two images of your own. `make image` builds the production kernel with exactly the capsules you chose, signed with development keys of this checkout. `make dev-image` builds a development twin of a profile, with throwaway keys and path-only attestation, and it is the one the machine choices of `make dev-boot` and the development IOMMU opt-ins apply to. Neither is a release: a release is `make build` and `make seal` with the release keys ([Make targets](make-targets.md)).

## 1. Check the machine

```
make doctor
```

It says for each target whether this machine can run it, and what to do where it cannot ([toolchain.md](toolchain.md#nix), [`tools/nonos_doctor/__init__.py:82`](../../tools/nonos_doctor/__init__.py#L82 "report")). A `note` line does not stop a build.

## 2. Choose what it carries

```
make menu
```

The menu shows the component catalogue by area and saves your choice to `.nonos-config` ([`mk/top/config.mk:9-10`](../../mk/top/config.mk#L9-L10 "menu")). On 2026-12-23 `tools/nonos-config --list` lists 167 components: 35 system capsules, 65 drivers, 12 network capsules, 21 applications, one language runtime and 33 tests and probes, which are closed until you open them. Eight stay on whatever you choose, because a system without them has no trust root, storage or policy: `proof-io`, `ramfs`, `keyring`, `entropy`, `crypto`, `vfs`, `policy` and `attest` ([`tools/nonos_config/catalogue.py:18`](../../tools/nonos_config/catalogue.py#L18 "MANDATORY")).

The top line names the pages and says how many changes are not saved; Tab goes to the next page and its number opens one ([`tools/nonos_menu/app.py:17`](../../tools/nonos_menu/app.py#L17 "PAGES")).

| page | what it is for |
|---|---|
| Start | the next sensible step, what this machine can do and the present choice |
| Profile | start from `full`, `minimal`, a profile of `tools/nix/config.nix` or a named choice |
| Components | each component on or off, with what a person gets from it, what it may do, what it needs and what needs it |
| Machine | the machine a boot starts, below |
| Security | attestation, which every image has, the anti-rollback index and the development opt-ins, below |
| Review | what the kernel refuses and why, what would start and not work, the changes, how the choice compares with `standard`, and the commands that do the same |
| Run | build, boot, test and write a USB stick, each with what it needs here and whose key signs it |

Turning a component on turns on what it needs: the capsules its Cargo feature turns on, and the services its `Capsule.mk` says it cannot work without ([Putting a program into an image](../userland/sdk/capsules.md#1-the-capsulemk)). Turning one off names what loses its need, `u` undoes and `U` brings it back ([`tools/nonos_menu/app.py:130`](../../tools/nonos_menu/app.py#L130 "turn")).

The kernel builds a desktop without its compositor, a wallet without a network and an image nobody can turn off. Review names each of these under "What works", with a start in QEMU that would stop or show nothing, and `f` turns on all that puts them right (`broken`, [`tools/nonos_config/jobs.py:106`](../../tools/nonos_config/jobs.py#L106 "broken")). Space toggles, `/` searches as you type, `f` shows only what is on, off or changed, `s` saves, `w` writes the choice under a name, `?` lists the keys and `q` quits, asking first when changes are unsaved.

A target of the Run page leaves the full screen, runs as `make TARGET` with its own output, prints its exit status and comes back on Enter ([`tools/nonos_menu/loop.py:71`](../../tools/nonos_menu/loop.py#L71 "run")). `make usb` still shows the disk and asks before it writes. `make seal` needs the release keys and is not started from the menu ([`tools/nonos_menu/pages/run.py:128`](../../tools/nonos_menu/pages/run.py#L128 "start")).

Colours follow the terminal: 24-bit, 256, 16 or none with `NO_COLOR`; `NONOS_MENU_THEME` set to `light` or `dark` and `NONOS_MENU_ASCII=1` decide where the terminal does not say ([`tools/nonos_menu/theme.py:51`](../../tools/nonos_menu/theme.py#L51 "light")). A terminal without a full screen, or `make menu PLAIN=1`, gets numbered prompts for the choice alone. A script can do the same without the menu ([configure-by-script.md](configure-by-script.md)):

```
tools/nonos-config --seed minimal --add driver-nvme --boot-smp 8 --boot-iommu intel
```

## 3. Choose the machine a boot starts

Each row is a variable of `make boot`; with `NONOS_BOOT_` before it, a line of `.nonos-config`; and in small letters after `--boot-`, an option of `tools/nonos-config` (`FIELDS`, [`tools/nonos_config/boots.py:53-73`](../../tools/nonos_config/boots.py#L53-L73 "FIELDS")). An empty value is the default.

| variable | values | what QEMU is given |
|---|---|---|
| `SMP` | 1 to 256 | that many CPUs; 256 is `MAX_CPUS` of the kernel ([`src/smp/constants.rs:20`](../../src/smp/constants.rs#L20 "MAX_CPUS")) |
| `IOMMU` | `intel`, `amd` or `off` | an emulated VT-d or AMD-Vi with interrupt remapping ([`tools/nonos_qemu/iommu.py:29-30`](../../tools/nonos_qemu/iommu.py#L29-L30 "intel")); a new choice has `intel`, since the kernel stops at start where nothing holds devices to their memory ([`src/memory/iommu/no_iommu_refusal.rs:28-29`](../../src/memory/iommu/no_iommu_refusal.rs#L28-L29 "CONSENT")) |
| `GPU` | `virtio-gpu`, `gop` or `bga` | the virtio GPU, the firmware framebuffer alone, or the Bochs display |
| `MEM` | such as `8G` or `4096M` | that much memory, 8G by default |
| `TPM` | `crb`, `tis` or `none` | a software TPM on either interface, or none |
| `NET` | `nat`, `isolated` or `off` | a network card that reaches out through this machine, one that reaches nothing past it, or no card |
| `CAPTURE` | `on` or `off` | each frame written to `target/boot-net.pcap` |
| `DATA` | `virtio`, `nvme` or `ahci` | the bus of the disk that carries the store ([`tools/nonos_qemu/lane_devices.py:79-82`](../../tools/nonos_qemu/lane_devices.py#L79-L82 "data=nvme")) |
| `BLANK` | 3 to 2048 | a second, empty NVMe disk of that many GiB, for the installer |
| `SCREEN` | such as `1280x800` | the screen `virtio-gpu` offers |
| `PACKAGE_DRIVE`, `MODEL_DRIVE` | a path | a [packages drive or a models drive](../userland/package-drive/README.md), read-only |

`make boot-image`, `make boot`, `make qemu`, `make dev-boot` and `make boot-full` take all of them, and the command line wins over the file ([`Makefile:92-108`](../../Makefile#L92-L108 "BOOT_HW")):

```
make dev-boot SMP=8 IOMMU=amd GPU=bga
```

A value no boot takes, such as `SMP=300` or `IOMMU=arm`, is refused on the line that would start QEMU, with exit status 2. `tools/nonos-config --check` says where the image has no driver for a part of this machine (`parts`, [`tools/nonos_config/jobs.py:55`](../../tools/nonos_config/jobs.py#L55 "parts")).

## 4. Build it

```
make image
```

`make image` builds what `.nonos-config` describes through the from-config lane, and tells you to run `make menu` first when there is no `.nonos-config` ([`mk/top/config.mk:29-30`](../../mk/top/config.mk#L29-L30 "image")). Before the build it checks the features you chose: a name `Cargo.toml` does not define is named, and so is each `compile_error!` of the kernel those features would set off, in the words of the kernel and with the file and line, and the build does not start (`check`, [`tools/nonos_own_image/__init__.py:71`](../../tools/nonos_own_image/__init__.py#L71 "check")). It finds those guards by walking the modules of the kernel from `src/lib.rs` with the `cfg` of each `mod` on the way, and it refuses only what is surely set off, so it never refuses what the compiler would build (`sites`, [`tools/nonos_own_image/guards.py:294`](../../tools/nonos_own_image/guards.py#L294 "sites")). After the build it proves the result: the record the kernel build writes, `target/kernel.profile`, has to name exactly the features asked, and the ESP has to hold the kernel and the loader; it then writes `target/own-image.json` with both feature lists and the sha256 of the config, the kernel and the loader (`prove`, [`tools/nonos_own_image/__init__.py:91`](../../tools/nonos_own_image/__init__.py#L91 "prove")). It enrolls the chosen capsules, builds the kernel with their features on top of `microkernel-core`, `nonos-production` and `capsule-serial-debug`, signs it and packs the ESP into `target/esp` ([`mk/20-build.mk:1473-1479`](../../mk/20-build.mk#L1473-L1479 "nonos-mk-from-config"), [`tools/nonos-config:41`](../../tools/nonos-config#L41 "BASE_FEATURES")).

The keys are the development keys of this checkout. The first `make image` makes them in `.nonos-keys`, which git ignores: the folder is open to you alone, each file is made once and never replaced, and `.keys/` is not read ([`tools/nonos_own_keys/__init__.py:118`](../../tools/nonos_own_keys/__init__.py#L118 "make")). Their public halves and the certificates go to `target/own-trust` ([`tools/nonos_own_keys/__init__.py:156`](../../tools/nonos_own_keys/__init__.py#L156 "trust")). Keep a copy of the folder if a machine trusts your images. The seal of a release refuses these keys and any copy of them ([`tools/nonos_seal/keys.py:75`](../../tools/nonos_seal/keys.py#L75 "refuse_own")), and `make doctor` says whether they are there.

`make boot-image` boots it in a window on the machine chosen above, with a TPM and firmware variables of its own in `target/own-machine`, so its rollback index refuses no other image. `make nonos-mk-run-from-config` boots it with no screen and the serial log in `target/qemu-serial.log` ([`mk/top/config.mk:33-34`](../../mk/top/config.mk#L33-L34 "boot-image"), [`mk/20-build.mk:1484-1508`](../../mk/20-build.mk#L1484-L1508 "nonos-mk-run-from-config")).

The development image takes your machine and the opt-ins:

```
make dev-image PROFILE=qemu
make dev-boot
```

The whole system, every capsule and driver of the `standard` profile, is one command to build, one to boot and one to gate:

```
make full
make boot-full SMP=8
make gate
```

Each first asks `tools/nonos-need` what it lacks on this machine, Nix (the command `NIX` names, `nix` unless set), the saved choice, the image, a KVM device, a clean checkout or the 70 GB the gate keeps free, and stops on a line naming it ([`tools/nonos_need/__init__.py:152-154`](../../tools/nonos_need/__init__.py#L152-L154 "needs")).

## 5. The development IOMMU opt-ins

Two kernel features loosen what the IOMMU holds a device to: `nonos-dev-unconfined-dma`, a device no IOMMU domain confines may still be claimed, and `nonos-dev-unremapped-interrupts`, a device is claimed where no unit remaps its interrupts. The menu lists both, and `make dev-image` passes those two names from `.nonos-config` as `--with-feature`, and nothing else written there ([`mk/top/dev.mk:13-19`](../../mk/top/dev.mk#L13-L19 "DEV_OPTINS")). `make image` never takes them: it always builds with `nonos-production`, and the kernel refuses either feature beside it at compile time ([`src/memory/iommu/dev_unconfined.rs:21-28`](../../src/memory/iommu/dev_unconfined.rs#L21-L28 "nonos-production"), [`src/memory/iommu/dev_unremapped.rs:23-30`](../../src/memory/iommu/dev_unremapped.rs#L23-L30 "nonos-production")). The kernels of the desktop profiles start from `nonos-production` too, `microkernel-desktop-gui` and the full desktop kernel of `standard` and `server` both, so their development twins refuse the opt-ins the same way, with the message of the kernel; on 2026-12-22 the one profile whose kernel does not is `core`, `microkernel-capsules` ([Profiles](profiles.md)):

```
make dev-image PROFILE=core
```

The flake builds the kernel with both opt-ins and no production feature as one of its feature sets, so the pair keeps compiling ([`tools/nix/checks.nix:15`](../../tools/nix/checks.nix#L15 "kernelFeatureSets")).

## What is not tested

None of these images was booted for this page: the container it was written in has no KVM. The suites of `tools/nonos_menu`, `tools/nonos_config` and `tools/nonos_make_help` hold the menu, the saved fields and the flags each boot target passes; they start a stand-in for `make`, never a build or a write to a disk.

## See also

- [Make targets](make-targets.md)
- [Profiles](profiles.md)
- [The seal](seal.md)
- [First boot](../install/first-boot.md)
