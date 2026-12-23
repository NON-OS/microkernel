# Build your own NONOS

From a fresh clone to an image of your own choosing: which capsules and drivers it carries, whether capsules are attested, and the machine it boots on. Every step names the file that does it. Counts are of this tree on 2026-12-22.

There are two images of your own. `make image` builds the production kernel with exactly the capsules you chose, signed with a local development key. `make dev-image` builds a development twin of a profile, with throwaway keys and path-only attestation, and it is the one the machine choices of `make dev-boot` and the development IOMMU opt-ins apply to. Neither is a release: a release is `make build` and `make seal` with the release keys ([Make targets](make-targets.md)).

## 1. Check the machine

```
make doctor
```

It checks that Nix reads the flake and whether QEMU has hardware virtualization, then prints the free disk against the 70 GB floor of the release gate, the 4 CPUs a boot takes by default, and whether host ports 2222 and 8080 are free for a forwarded boot ([`mk/top/boot.mk:52-65`](../../mk/top/boot.mk#L52-L65 "doctor"), [`tools/nonos_doctor/__init__.py:26-31`](../../tools/nonos_doctor/__init__.py#L26-L31 "GATE_FREE_GB")). A `note` line does not stop a build.

## 2. Choose what it carries

```
make menu
```

The menu shows the component catalogue by area and saves your choice to `.nonos-config` ([`mk/top/config.mk:8-11`](../../mk/top/config.mk#L8-L11 "menu")). On 2026-12-22 `tools/nonos-config --list` lists 167 components: 67 system capsules, 67 drivers, 12 network capsules and 21 applications. Eight stay on whatever you choose, because a system without them has no trust root, storage or policy: `proof-io`, `ramfs`, `keyring`, `entropy`, `crypto`, `vfs`, `policy` and `attest` ([`tools/nonos-config:43-45`](../../tools/nonos-config#L43-L45 "MANDATORY_SLUGS")).

The screen has the sections on the left, their items in the middle and the help of the selected item on the right: what it is, the first sentence of the Role of its README, its feature, service and capability mask, what it needs and the `Capsule.mk` it comes from ([`tools/nonos_menu/view.py`](../../tools/nonos_menu/view.py)). The header shows the profile, how many capsules are on and how many changes are not saved. No image size is shown: it is known only after a build.

| section | what it sets |
|---|---|
| Profile | start again from `full`, `minimal` or a profile of `tools/nix/config.nix`, by its kernel features |
| System capsules, Network, Applications | each capsule on or off |
| Drivers | each driver, grouped by bus: USB hosts and devices, VirtIO, hypervisor devices, I2C and SPI, display, platform and PCI |
| Hardware | the machine a boot starts, below |
| Security | the development opt-ins, below; the anti-rollback index is shown and kept |
| Proofs | capsule attestation and kernel self-attestation |
| Build | what `make image` and `make dev-image` build and sign with; shown only |

Turning an item on turns on what it needs: the capsules its Cargo feature turns on, and a host controller for a USB, I2C or SPI device when none is on, since the kernel starts no such device without one. Turning off something others need asks first ([`tools/nonos_menu/catalogue.py`](../../tools/nonos_menu/catalogue.py)). Space toggles, `/` searches every item as you type, `d` shows the changes from the saved file, `u` undoes, `S` saves, `?` lists the keys and `q` quits, asking first when changes are unsaved.

On a terminal without full-screen support, or with `make menu PLAIN=1`, the same choices are asked as numbered prompts. The menu writes nothing itself: it runs `tools/nonos-config` with flags, which checks every value and writes the file ([`tools/nonos-config:214-226`](../../tools/nonos-config#L214-L226 "check_hardware")). A script can do the same without the menu:

```
tools/nonos-config --seed minimal --add driver-nvme --boot-smp 8 --boot-iommu intel
```

## 3. Choose the machine a boot starts

| field | values | what QEMU is given |
|---|---|---|
| CPUs | 1 to 256, or the default of `nonos-qemu` | `--smp N`; 256 is `MAX_CPUS` of the kernel ([`src/smp/constants.rs:20`](../../src/smp/constants.rs#L20 "MAX_CPUS")) |
| IOMMU | `off`, `intel` or `amd` | `intel-iommu` or `amd-iommu` with interrupt remapping, so VT-d or AMD-Vi runs under QEMU ([`tools/nonos_qemu/iommu.py:29-30`](../../tools/nonos_qemu/iommu.py#L29-L30 "intel")) |
| display | `virtio-gpu`, `gop` or `bga` | the virtio GPU, the firmware framebuffer alone, or the Bochs display ([`tools/nonos_qemu/lane_devices.py:59-64`](../../tools/nonos_qemu/lane_devices.py#L59-L64 "gpu=bga")) |

`make boot`, `make qemu` and `make dev-boot` read these from `.nonos-config` as the defaults of `SMP`, `IOMMU` and `GPU`, and the command line wins over them ([`Makefile:51-69`](../../Makefile#L51-L69 "BOOT_HW")):

```
make dev-boot SMP=8 IOMMU=amd GPU=bga
```

A value no boot takes, such as `SMP=300` or `IOMMU=arm`, is refused on the line that would start QEMU, with exit status 2.

## 4. Build it

```
make image
```

`make image` builds what `.nonos-config` describes through the from-config lane, and tells you to run `make menu` first when there is no `.nonos-config` ([`mk/top/config.mk:27-29`](../../mk/top/config.mk#L27-L29 "image")). Before the build it checks the features you chose: a name `Cargo.toml` does not define is named, and so is each `compile_error!` of the kernel those features would set off, in the words of the kernel and with the file and line, and the build does not start (`check`, [`tools/nonos_own_image/__init__.py:71`](../../tools/nonos_own_image/__init__.py#L71 "check")). It finds those guards by walking the modules of the kernel from `src/lib.rs` with the `cfg` of each `mod` on the way, and it refuses only what is surely set off, so it never refuses what the compiler would build (`sites`, [`tools/nonos_own_image/guards.py:293`](../../tools/nonos_own_image/guards.py#L293 "sites")). After the build it proves the result: the record the kernel build writes, `target/kernel.profile`, has to name exactly the features asked, and the ESP has to hold the kernel and the loader; it then writes `target/own-image.json` with both feature lists and the sha256 of the config, the kernel and the loader (`prove`, [`tools/nonos_own_image/__init__.py:91`](../../tools/nonos_own_image/__init__.py#L91 "prove")). It enrolls the chosen capsules, builds the kernel with their features on top of `microkernel-core`, `nonos-production` and `capsule-serial-debug`, signs it with the local development key and packs the ESP into `target/esp` ([`mk/20-build.mk:1443-1449`](../../mk/20-build.mk#L1443-L1449 "nonos-mk-from-config"), [`tools/nonos-config:41`](../../tools/nonos-config#L41 "BASE_FEATURES")). Its boot is `make nonos-mk-run-from-config`, a headless boot with the serial log in `target/qemu-serial.log`; it takes `QEMU_SMP`, not the machine fields above ([`mk/20-build.mk:1453-1461`](../../mk/20-build.mk#L1453-L1461 "nonos-mk-run-from-config")).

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

Each first asks `tools/nonos-need` what it lacks on this machine, Nix (the command `NIX` names, `nix` unless set), the saved choice, the image, a KVM device, a clean checkout or the 70 GB the gate keeps free, and stops on a line naming it ([`tools/nonos_need/__init__.py:57-82`](../../tools/nonos_need/__init__.py#L57-L82 "needs")).

## 5. The development IOMMU opt-ins

Two kernel features loosen what the IOMMU holds a device to: `nonos-dev-unconfined-dma`, a device no IOMMU domain confines may still be claimed, and `nonos-dev-unremapped-interrupts`, a device is claimed where no unit remaps its interrupts. The menu lists both, and `make dev-image` passes those two names from `.nonos-config` as `--with-feature`, and nothing else written there ([`mk/top/dev.mk:13-19`](../../mk/top/dev.mk#L13-L19 "DEV_OPTINS")). `make image` never takes them: it always builds with `nonos-production`, and the kernel refuses either feature beside it at compile time ([`src/memory/iommu/dev_unconfined.rs:21-28`](../../src/memory/iommu/dev_unconfined.rs#L21-L28 "nonos-production"), [`src/memory/iommu/dev_unremapped.rs:23-30`](../../src/memory/iommu/dev_unremapped.rs#L23-L30 "nonos-production")). The kernels of the desktop profiles start from `nonos-production` too, `microkernel-desktop-gui` and the full desktop kernel of `standard` and `server` both, so their development twins refuse the opt-ins the same way, with the message of the kernel; on 2026-12-22 the one profile whose kernel does not is `core`, `microkernel-capsules` ([Profiles](profiles.md)):

```
make dev-image PROFILE=core
```

The flake builds the kernel with both opt-ins and no production feature as one of its feature sets, so the pair keeps compiling ([`tools/nix/checks.nix:15`](../../tools/nix/checks.nix#L15 "kernelFeatureSets")).

## What is not tested

None of these images was booted for this page: the container it was written in has no KVM. The menu, the saved fields and the flags each boot target passes are held by `tools/nonos_menu` and `tools/nonos_make_help`.

## See also

- [Make targets](make-targets.md)
- [Profiles](profiles.md)
- [The seal](seal.md)
- [First boot](../install/first-boot.md)
