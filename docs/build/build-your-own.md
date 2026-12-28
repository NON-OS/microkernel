# Build your own NONOS

From a fresh clone to an image of your own choosing: which capsules and drivers it carries, whether capsules are attested, and the machine it boots on. Every step names the file that does it. Counts are of this tree on 2026-12-22.

There are two images of your own. `make image` builds the production kernel with exactly the capsules you chose, signed with development keys of this checkout. `make dev-image` builds a development twin of a profile, with throwaway keys and path-only attestation, and it is the one the machine choices of `make dev-boot` and the development IOMMU opt-ins apply to. Neither is a release: a release is `make build` and `make seal` with the release keys ([Make targets](make-targets.md)). The image of `make image` is built without `nonos-release` and without the boot aggregate. Its kernel does not refuse to start when its loader checked no STARK proof of it (`may_start`, [`src/boot/handoff/types/proof_said.rs:39`](../../src/boot/handoff/types/proof_said.rs#L39 "may_start")), and no proof covers every program at once before init; each program is still checked when it starts. The table at the end of `make image` says so on its `not` line (`NOT_RELEASE`, [`tools/nonos_make_words/images.py:29`](../../tools/nonos_make_words/images.py#L29 "NOT_RELEASE")), and on the machine About says Development image and, under System, Not checked beside Programs proved at boot (`programs`, [`userland/capsule_about/src/about/sheet/system.rs:59`](../../userland/capsule_about/src/about/sheet/system.rs#L59 "programs")).

## 1. Check the machine

```
make doctor
```

It says for each target whether this machine can run it, and what to do where it cannot ([toolchain.md](toolchain.md#nix), [`tools/nonos_doctor/__init__.py:82`](../../tools/nonos_doctor/__init__.py#L82 "report")). A `note` line does not stop a build.

## 2. Choose what it carries

```
make menu
```

`:menu` opens on what you are building: a desktop, a private laptop, a server, an air-gapped machine, a small system, or everything ([`tools/nonos_config/goals.py:26`](../../tools/nonos_config/goals.py#L26 "GOALS")). Each is a whole choice, and Enter takes it. Your last choice and the ones you gave a name open from the same page. The choice is saved to `.nonos-config` ([`mk/top/config.mk:9-10`](../../mk/top/config.mk#L9-L10 "menu")). Seven components stay on whatever you choose, because a system without them has no trust root, storage or policy ([`tools/nonos_config/catalogue.py:23`](../../tools/nonos_config/catalogue.py#L23 "MANDATORY")).

The menu opens on caps: one row per program the catalogue knows, the rights its `Capsule.mk` requires as 13 hex digits, then one column per right some program holds, `x` required, `o` optional, `·` not held, and on the right what the program under the cursor holds and how many programs hold each of those rights ([`tools/nonos_scope/caps.py:34`](../../tools/nonos_scope/caps.py#L34 "draw")). Space puts a program in the choice with what it needs, or takes it out; `c` sorts by the chosen column, `d` sets the choice beside each goal, `/` finds a program, `:w` writes the choice, `:q` leaves, and `:menu` opens the pages below. `python3 -m nonos_scope --json` prints the same facts.

Enter opens the listing of the program under the cursor, read from its built file by the `llvm-objdump` of the pinned toolchain ([`tools/nonos_scope/listing.py:226`](../../tools/nonos_scope/listing.py#L226 "draw")): its functions on the left, its code in the middle with the bytes of the cursor's instruction below, and on the right every kernel call it makes with the right that call needs. A function that only wraps one kernel call is named as libc names that call, the gate is `mk_call`, and every other function is `sub_` and its address. Enter follows a call or a jump, `x` lists what calls or jumps to the cursor, `g` goes to a name or an address and Esc goes back. A program not built says so and names the command that builds it. `python3 -m nonos_scope listing input_router` prints the listing as text.

Space in the listing opens the graph of the function under the cursor ([`tools/nonos_scope/graph.py:197`](../../tools/nonos_scope/graph.py#L197 "draw")): its blocks in layers from the top, each with its `loc_` name and its count of instructions, the lines between them ending in an arrowhead at the block they lead to, a jump taken in the accent colour and the fall to the next block in grey. Above it are the size of the function, its counts, what it calls and the data it reads. The arrows move between blocks, Enter opens the listing at a block and Esc goes back.

`:menu` opens the pages below in the same colours and bars, the loader, the keys, the tries and the personal settings among them, and leaving them comes back to caps ([`tools/nonos_scope/pages.py:55`](../../tools/nonos_scope/pages.py#L55 "run")). `:make image` starts the image as the Build page does, and so do `:make run`, `usb`, `test`, `status`, `doctor` and `release`; a change not yet written with `:w` is kept from both.

The names on the left are the pages ([`tools/nonos_menu/facts/index.py:8`](../../tools/nonos_menu/facts/index.py#L8 "RAIL")):

| page | what it is for |
|---|---|
| Apps, System, Hardware, Network, AI | each component on or off, with what it may do, what it needs and what the kernel refuses it; Enter opens its details |
| Programs | Python and each tool of the Terminal, each on or off, with what it does and how large make built it, the other runtimes, and each language the stick of make full carries with the words that run it in the Terminal, its version and size ([`tools/nonos_menu/facts/parts.py:102`](../../tools/nonos_menu/facts/parts.py#L102 "programs")) |
| Personal | the name of the system, the first setup, and what that setup asks for |
| Security | what protects the image and where it is weaker than a release, the loader, the oldest version that may start, your keys, and the options for development |
| Try it | the machine a start in a window gets, below, and the starts |
| Build | build, start, write to a USB stick, test, compare, and the same choice as a command |

On Linux, Hardware also lists the devices of this computer with the driver of each, and can keep only those ([`tools/nonos_menu/devices.py:83`](../../tools/nonos_menu/devices.py#L83 "only")). Turning a component on turns on what it needs: the capsules its Cargo feature turns on, and the services its `Capsule.mk` says it cannot work without ([Putting a program into an image](../userland/sdk/capsules.md#1-the-capsulemk)). Turning one off names what loses its need ([`tools/nonos_menu/app.py:149`](../../tools/nonos_menu/app.py#L149 "turn")).

The kernel builds a desktop without its compositor and an image nobody can use. The menu stops before such a build with one sentence on what is lost, and Enter puts it right (`problems`, [`tools/nonos_menu/facts/problem.py:60`](../../tools/nonos_menu/facts/problem.py#L60 "problems")). Building runs behind the menu. The bar counts the parts the build has signed and the steps it has done, and moves for nothing else ([`tools/nonos_menu/facts/steps.py:94`](../../tools/nonos_menu/facts/steps.py#L94 "share")); the log is `target/make-image.log` ([`tools/nonos_menu/builder.py:16`](../../tools/nonos_menu/builder.py#L16 "LOG")). Any other target leaves the full screen and runs as `make TARGET` with its own output ([`tools/nonos_menu/loop.py:20`](../../tools/nonos_menu/loop.py#L20 "on_terminal")). `make usb` still shows the disk and asks before it writes, and the menu never fills the disk in. A release is not sealed from here.

Space turns a row on or off, Enter opens it, `/` finds a component, a setting or a target, `u` undoes, `r` does it once more, `b` goes to the build, `s` saves, `w` saves under a name, `?` explains the marked row and `q` leaves, asking first when a change is unsaved. The menu asks the terminal what it can show: pictures, 24-bit colours, a light background ([`tools/nonos_menu/able.py:66`](../../tools/nonos_menu/able.py#L66 "ask")). `NO_COLOR`, `NONOS_MENU_THEME` set to `light` or `dark`, and `NONOS_MENU_ASCII=1` decide for it. A terminal without a full screen, or `make menu PLAIN=1`, gets numbered prompts for the choice alone. A script can do the same without the menu ([configure-by-script.md](configure-by-script.md)):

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
| `DATA` | `virtio`, `nvme` or `ahci` | the bus of the disk that carries the store ([`tools/nonos_qemu/lane_devices.py:96-99`](../../tools/nonos_qemu/lane_devices.py#L96-L99 "data=nvme")) |
| `BLANK` | 3 to 2048 | a second, empty NVMe disk of that many GiB, for the installer |
| `SCREEN` | such as `1280x800` | the screen `virtio-gpu` offers |
| `PACKAGE_DRIVE`, `MODEL_DRIVE` | a path | a [packages drive or a models drive](../userland/package-drive/README.md), read-only |

`make boot-image`, `make boot`, `make qemu`, `make dev-boot` and `make boot-full` take all of them, and the command line wins over the file ([`Makefile:82-108`](../../Makefile#L82-L108 "BOOT_HW")):

```
make dev-boot SMP=8 IOMMU=amd GPU=bga
```

A value no boot takes, such as `SMP=300` or `IOMMU=arm`, is refused on the line that would start QEMU, with exit status 2. `tools/nonos-config --check` says where the image has no driver for a part of this machine (`parts`, [`tools/nonos_config/jobs.py:55`](../../tools/nonos_config/jobs.py#L55 "parts")).

## 4. Build it

```
make image
```

`make image` builds what `.nonos-config` describes through the from-config lane, and tells you to run `make menu` first when there is no `.nonos-config` ([`mk/top/config.mk:39-40`](../../mk/top/config.mk#L39-L40 "image")). Before the build it checks the features you chose: a name `Cargo.toml` does not define is named, and so is each `compile_error!` of the kernel those features would set off, in the words of the kernel and with the file and line, and the build does not start (`check`, [`tools/nonos_own_image/__init__.py:93`](../../tools/nonos_own_image/__init__.py#L93 "check")). It finds those guards by walking the modules of the kernel from `src/lib.rs` with the `cfg` of each `mod` on the way, and it refuses only what is surely set off, so it never refuses what the compiler would build (`sites`, [`tools/nonos_own_image/guards.py:294`](../../tools/nonos_own_image/guards.py#L294 "sites")). After the build it proves the result: the record the kernel build writes, `target/kernel.profile`, has to name exactly the features asked, and the ESP has to hold the kernel and the loader; it then writes `target/own-image.json` with both feature lists and the sha256 of the config, the kernel and the loader (`prove`, [`tools/nonos_own_image/__init__.py:113`](../../tools/nonos_own_image/__init__.py#L113 "prove")). It enrolls the chosen capsules, builds the kernel with their features on top of `microkernel-core`, `nonos-production` and `capsule-serial-debug`, signs it and packs the ESP into `target/esp` ([`mk/20-build.mk:1474-1480`](../../mk/20-build.mk#L1474-L1480 "nonos-mk-from-config"), [`tools/nonos-config:41`](../../tools/nonos-config#L41 "BASE_FEATURES")).

The keys are the development keys of this checkout. The first `make image` makes them in `.nonos-keys`, which git ignores: the folder is open to you alone, each file is made once and never replaced, and `.keys/` is not read ([`tools/nonos_own_keys/__init__.py:127`](../../tools/nonos_own_keys/__init__.py#L127 "make")). Their public halves and the certificates go to `target/own-trust` ([`tools/nonos_own_keys/__init__.py:165`](../../tools/nonos_own_keys/__init__.py#L165 "trust")). The most any capsule may do is written for the capsules you chose, not taken from the release, and the build stops without that file ([`mk/20-build.mk:1178`](../../mk/20-build.mk#L1178 "NONOS_IMAGE_CEILING")). Keep a copy of the folder if a machine trusts your images. The seal of a release refuses these keys and any copy of them ([`tools/nonos_seal/keys.py:81`](../../tools/nonos_seal/keys.py#L81 "refuse_own")), and `make doctor` says whether they are there.

`make boot-image` boots it in a window on the machine chosen above, with a TPM and firmware variables of its own in `target/own-machine`, so its rollback index refuses no other image. `make boot-image HEADLESS=1` boots it with no screen and the serial log in `target/qemu-serial.log`, until the kernel prints its features or `TIMEOUT=` seconds pass (600 by default), and then holds the log to the choice. The kernel prints `[IMAGE] features`, the number of features it was built with and the sha256 of their names (`build_features_digest.rs`); `tools/nonos-own-image started` computes the same from `.nonos-config` and refuses a log of any other build, and a log in which a capsule of the catalogue the choice leaves out was spawned, each refusal with what to do next (`started`, `tools/nonos_own_image/started.py`). From an empty clone, a goal goes from choice to a started image in three commands:

```
tools/nonos-config --goal "Private laptop"
make image
make boot-image HEADLESS=1
```

Not tested in this release.

A choice handed to another checkout gives the same features there, and the same `[IMAGE]` line, but not the same signed bytes: each checkout signs with its own development keys. `make nonos-mk-run-from-config` boots it with no screen and no check ([`mk/top/config.mk:71-72`](../../mk/top/config.mk#L71-L72 "boot-image"), [`mk/20-build.mk:1486-1510`](../../mk/20-build.mk#L1486-L1510 "nonos-mk-run-from-config")).

The development image takes your machine and the opt-ins:

```
make dev-image PROFILE=qemu
make dev-boot
```

Every app and service a person can use, on the `standard` profile, is one command to build, one to boot and one to gate; `make full` leaves out the test runners and the drivers held back, and names each driver at its end ([`tools/nonos_config/full.py:16-25`](../../tools/nonos_config/full.py#L16-L25 "APPS")):

```
make full
make boot-full SMP=8
make gate
```

Each first asks `tools/nonos-need` what it lacks on this machine, Nix (the command `NIX` names, `nix` unless set), the saved choice, the image, a KVM device, a clean checkout or the 70 GB the gate keeps free, and stops on a line naming it ([`tools/nonos_need/__init__.py:166-168`](../../tools/nonos_need/__init__.py#L166-L168 "needs")).

The same steps, from the doctor to a Power Off of the disk the image installed, are one command, `tools/nonos-full-run`. Its stages are doctor, build, boot, terminal, apps, install, installed and again, each with a time limit, its own folder and log, and a verdict; a stage whose needs did not pass is skipped and the rest go on, and the run ends in a table of stage, result, time and log ([`tools/nonos_full_run/stages.py:42`](../../tools/nonos_full_run/stages.py#L42 "STAGES")). It asks for 150 GB free before the build and 100 GB before each later stage, and stops itself below them ([`tools/nonos_full_run/run.py:163`](../../tools/nonos_full_run/run.py#L163 "start_gb")). The image of a commit is built once and stamped; `--from STAGE` takes the stages before it as done ([`tools/nonos_full_run/run.py:37`](../../tools/nonos_full_run/run.py#L37 "built.json")). Each boot is the image as a stick, since the full image keeps its toolchains where only a stick boots them ([`tools/nonos_full_run/stages.py:135`](../../tools/nonos_full_run/stages.py#L135 "--stick")). Its doctor stage makes each language image the stick lacks with `tools/nonos-mirror-folder`, saying the size and time of each ([`tools/nonos_dev_image/medium.py:109`](../../tools/nonos_dev_image/medium.py#L109 "MAKING")), so the run is one command on a server: all six take about 36 min and 1.2 GB on a host of 4 cores. Before make full builds, the doctor asks for the disk of the build and of those images beside it: the making of each the mirror folder lacks, and the copies a build lays of every image, read from the sizes their pins name ([`tools/nonos_dev_image/medium.py:119`](../../tools/nonos_dev_image/medium.py#L119 "room_mb")). Its terminal stage builds and runs a program in each language inside its image: C with cc and with make, ripgrep 15 with cargo offline from the source the Rust image ships, a Go module, a node script and npm, each passing on the `[TERM-LANG]` line its word leaves with its status ([`tools/nonos_full_run/items.toml:8`](../../tools/nonos_full_run/items.toml#L8 "TERM-LANG")). `tools/nonos-full-run --dry-run` prints every command, machine and steps file, and holds each step, each line waited for, each program and each name killed to the tree, with no KVM ([`tools/nonos_full_run/tree.py:81`](../../tools/nonos_full_run/tree.py#L81 "problems")); a line waited for is held by the rule of the test image, on the kernel features of the full image.

Every program of the tree is accounted for. Each directory under `userland` with a `Capsule.mk` is a component the menu offers, a proof or test program, which says so with `CAPSULE_KIND := test` and runs only in its test lane, or is named with the reason no person can choose it: programs make builds and no image carries, a program not yet signed, and drivers not ready to ship ([`tools/nonos_config/full.py:68`](../../tools/nonos_config/full.py#L68 "OUTSIDE")). A directory in none of these fails the configuration suite (`outside`, [`tools/nonos_config/full.py:123`](../../tools/nonos_config/full.py#L123 "outside")).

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
