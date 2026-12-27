# Toolchain

Set up a machine to build NONOS, and look up the one pinned version of each compiler and tool the build uses.

## On your machine

The build needs Nix. Beyond it, you need `git` to fetch the source and GNU `make` to type the short commands of the [Makefile](../../Makefile). Every compiler and tool the build runs comes from the flake, and the development shell brings its own copy of each tool it lists rather than taking one from the host (`tools`, [`tools/nix/shell.nix:14-27`](../../tools/nix/shell.nix#L14-L27 "tools")).

| host | how |
|---|---|
| Linux on x86_64 or aarch64 | install Nix |
| macOS on Apple silicon | install Nix; the `git`, `make` and `python3` of the Command Line Tools are enough |
| Windows | WSL2 with a Linux distribution in it, then the Linux steps; or the devcontainer |

The flake evaluates for the hosts its `systems` list names: `x86_64-linux`, `aarch64-linux` and `aarch64-darwin` (`flake.nix:38-39`). An Intel Mac is not a host, because nixpkgs no longer builds for it. `make` reads the host first and says so before it starts anything, and in a Windows shell outside WSL2 it names WSL2 (`HOSTS`, [`mk/top/host.mk:7-22`](../../mk/top/host.mk#L7-L22 "HOSTS")). CI builds on Windows inside WSL2 with Ubuntu 24.04, installing only `curl`, `xz-utils`, `git`, `make` and `ca-certificates` before Nix (`additional-packages`, [`.github/workflows/ci-windows.yml:58`](../../.github/workflows/ci-windows.yml#L58 "additional-packages")).

The devcontainer in `.devcontainer/` is a pinned Debian bookworm image with `git`, `make`, `curl` and Nix; every build tool still comes from the flake (`apt-get`, `.devcontainer/Dockerfile:6-10`). It runs `privileged`, because the Nix sandbox needs namespaces a default container does not grant (`.devcontainer/devcontainer.json:5`).

## Nix

Install Nix from [nixos.org](https://nixos.org/download) and open a new terminal. `make` turns flakes on for every `nix` it starts, through `NIX_CONFIG`, and keeps what that variable already held (`NIX_FLAKES`, [`Makefile:57-62`](../../Makefile#L57-L62 "NIX_FLAKES")). To type `nix` commands by hand, turn them on in your Nix configuration too:

```
mkdir -p ~/.config/nix
echo 'experimental-features = nix-command flakes' >> ~/.config/nix/nix.conf
```

Not tested in this release.

The repository names no minimum Nix version. The devcontainer installs Nix 2.34.6, with the installer held to its sha256 (`NIX_INSTALLER_SHA256`, `.devcontainer/Dockerfile:22-27`). The commands on these pages not marked as untested were run with Nix 2.34.6. CI installs Nix with flakes and `sandbox = true` (`extra_nix_config`, `.github/actions/nix-setup/action.yml:27-33`).

Check the machine:

```
make doctor
```

It prints a line for the host, Nix, the free disk, the memory, the CPUs and hardware virtualization, then one for each target: `yes`, `first` when another target has to make something before it, or `no`, with what to do. It ends with `This machine can build NONOS: make` when `make build` can start (`report`, [`tools/nonos_doctor/__init__.py:82`](../../tools/nonos_doctor/__init__.py#L82 "report")).

| what a target needs | value |
|---|---|
| free disk of a first build | 35 GB, where the checkout and `/nix` are, and on drive `C:` under WSL2 (`BUILD_FREE_GB`, [`tools/nonos_need/__init__.py:35`](../../tools/nonos_need/__init__.py#L35 "BUILD_FREE_GB")) |
| free disk of a first `make check` | 60 GB, or 25 GB after a build (`CHECK_FREE_GB`, [`tools/nonos_need/__init__.py:36-38`](../../tools/nonos_need/__init__.py#L36-L38 "CHECK_FREE_GB")) |
| memory | 4 GB; below 8 GB, `JOBS=1` builds one thing at a time (`LEAST_MEM_GB`, [`tools/nonos_need/__init__.py:40-41`](../../tools/nonos_need/__init__.py#L40-L41 "LEAST_MEM_GB")) |
| a path | without a space for `make image`, whose lane make itself builds (`space_in_path`, [`tools/nonos_need/__init__.py:83`](../../tools/nonos_need/__init__.py#L83 "space_in_path")) |

The disk figures come from one WSL2 build, which held 32 GB when it ended; `NONOS_MIN_FREE_GB=0` starts a target below them. Each target asks the same rules before it starts, so none stops for a missing tool or a full disk after an hour. `make doctor FOR=usb` judges one target, and `make doctor JSON=1` prints the whole report for a script. `tools/nonos-doctor` exits 0 when each target asked for can start, 1 when the machine lacks something, 3 when another target comes first and 64 on a wrong word ([`tools/nonos_doctor/__main__.py:8-12`](../../tools/nonos_doctor/__main__.py#L8-L12 "exit status")); `make` turns any of those but 0 into its own 2.

The tools `make` runs before the flake shell take the `python3` of the host from 3.9 on, and that of the flake otherwise ([`tools/nonos-python:9-20`](../../tools/nonos-python#L9-L20 "python3")). `scripts/check_host_portable.py` holds them, the Makefiles and their recipes to GNU make 3.81, bash 3.2, the BSD tools and Python 3.9, which macOS ships ([`scripts/check_host_portable.py:7-10`](../../scripts/check_host_portable.py#L7-L10 "macOS")).

## Rust

`rust-toolchain.toml` pins the `channel` to `nightly-2026-01-16` with the `rust-src`, `llvm-tools-preview`, `clippy` and `rustfmt` components and the `minimal` profile (`rust-toolchain.toml:1-4`). The flake reads that same file through rust-overlay (`fromRustupToolchainFile`, [`tools/nix/pins.nix:10`](../../tools/nix/pins.nix#L10 "fromRustupToolchainFile")), so rustup and the flake cannot drift apart.

The flake derives four toolchains from the one pin:

| toolchain | targets added | used for |
|---|---|---|
| `rust`, [`tools/nix/pins.nix:10`](../../tools/nix/pins.nix#L10 "rust") | none | the kernel, the [capsules](../overview/glossary-boot-root-record.md#capsule) and the host tools |
| `rustUefi`, [`tools/nix/pins.nix:13`](../../tools/nix/pins.nix#L13 "rustUefi") | `x86_64-unknown-uefi` | the bootloader |
| `rustShell`, [`tools/nix/pins.nix:19`](../../tools/nix/pins.nix#L19 "rustShell") | `x86_64-unknown-uefi`, `wasm32-unknown-unknown` | the development shell and the STARK verifier for the web |
| `rustMusl`, [`tools/nix/pins.nix:20`](../../tools/nix/pins.nix#L20 "musl") | `x86_64-unknown-linux-musl` | the Rust programs of the Linux userland, such as ripgrep and fd |

The bootloader has its own `rust-toolchain.toml` with the same `channel` and the UEFI target ([`nonos-bootloader/rust-toolchain.toml:2-4`](../../nonos-bootloader/rust-toolchain.toml#L2-L4 "channel")).

Capsules that use `std` build against a copy of the pinned standard library with the NONOS platform layer of `toolchain/nonos-std` applied; the pinned toolchain itself is never patched (`mkRustStd`, [`tools/nix/capsules.nix:20-24`](../../tools/nix/capsules.nix#L20-L24 "mkRustStd")).

## Target files

NONOS targets are custom target files, built with `-Zbuild-std`:

| file | what it builds | settings that matter |
|---|---|---|
| [x86_64-nonos.json](../../x86_64-nonos.json) | the x86_64 kernel | `features` turns off MMX, SSE and AVX and turns on soft float (`x86_64-nonos.json:21-22`) |
| [aarch64-nonos.json](../../aarch64-nonos.json) | the aarch64 kernel | `features` asks for strict alignment, pointer authentication, MTE and RNDR (`aarch64-nonos.json:21`) |
| [userland/x86_64-nonos-user.json](../../userland/x86_64-nonos-user.json) | every capsule on x86_64 | `features` keeps SSE and SSE2 ([`userland/x86_64-nonos-user.json:21`](../../userland/x86_64-nonos-user.json#L21 "features")) |
| [userland/aarch64-nonos-user.json](../../userland/aarch64-nonos-user.json) | capsules for aarch64 | an aarch64 user target |
| [userland/riscv64-nonos-user.json](../../userland/riscv64-nonos-user.json) | capsules for riscv64 | a riscv64 user target |

The kernel target links with `rust-lld`, aborts on panic, disables the red zone and uses the `kernel` code model with static relocation (`linker`, `x86_64-nonos.json:15-32`). The x86_64 user target builds position independent executables and keeps the red zone (`relocation`, [`userland/x86_64-nonos-user.json:30-40`](../../userland/x86_64-nonos-user.json#L30-L40 "relocation")).

The flake builds the kernel for `x86_64-nonos.json` with `-Zbuild-std=core,alloc` and `compiler-builtins-mem` (`cargo`, [`tools/nix/image.nix:173-177`](../../tools/nix/image.nix#L173-L177 "kernelBlobsDropTest")), every capsule for the `x86_64-nonos-user` target (`userTarget`, [`tools/nix/capsules.nix:11`](../../tools/nix/capsules.nix#L11 "userTarget")), and the loader for `x86_64-unknown-uefi` (`cargo`, [`tools/nix/image.nix:197-198`](../../tools/nix/image.nix#L197-L198 "name")). The tree has no riscv64 kernel target file; [the architectures pages](../architectures/README.md) say what each architecture runs.

## Other compilers and tools

CMake, Go and clang come from nixpkgs, and each version below is asserted when the flake evaluates, so a nixpkgs update that moves one fails at once (`assert`, [`tools/nix/pins.nix:79-82`](../../tools/nix/pins.nix#L79-L82 "assert")). Zig does not come from nixpkgs: the build uses the 0.16.0 release tarball from ziglang.org for the host, held to the sha256 in `tools/nix/sources.txt` (`zigPlatform`, [`tools/nix/userland.nix:27-37`](../../tools/nix/userland.nix#L27-L37 "zigPlatform")).

| tool | version | builds |
|---|---|---|
| Zig | 0.16.0, the ziglang.org release | the C programs of the Linux userland, and BusyBox |
| CMake | 4.4.3 | the CMake builds of the Linux userland |
| Go | 1.26.8 | the Go programs of the Linux userland, such as gojq |
| clang | major version 21 | every C file built into a NONOS binary, such as the kernel PQClean code |

Python is 3.12, with the `cryptography` package for the scripts that need it (`pythonTools`, [`tools/nix/pins.nix:55-59`](../../tools/nix/pins.nix#L55-L59 "swtpm")). On Linux the software [TPM](../overview/glossary-stark-proof.md#tpm) is swtpm 0.9.0 on libtpms 0.9.6, the released pair the live TPM proofs run against; on macOS it is the swtpm nixpkgs builds (`swtpm`, [`tools/nix/pins.nix:55-59`](../../tools/nix/pins.nix#L55-L59 "swtpm")). QEMU and its UEFI firmware come from nixpkgs, and the firmware is the QEMU own build of edk2 (`firmware`, [`tools/nix/shell.nix:10-11`](../../tools/nix/shell.nix#L10-L11 "firmware")).

## The development shell

```
make shell
```

Not tested in this release.

`make shell` runs `nix develop` (`shell`, [`Makefile:144-145`](../../Makefile#L144-L145 "shell")). The shell carries the pinned Rust with its standard library layer, Zig, CMake, Python, clang and LLVM, QEMU, swtpm, the image tools (`xorriso`, `mtools`, `gptfdisk`, `dosfstools`), the signing and hashing tools (`osslsigncode`, `openssl`, `b3sum`), Node.js, `cargo-audit`, `cargo-deny`, `cargo-cyclonedx`, GNU make, git, jq and perl (`tools`, [`tools/nix/shell.nix:14-49`](../../tools/nix/shell.nix#L14-L49 "tools")). On Linux it adds `sbsigntool` and `tpm2-tools` (`linuxOnly`, [`tools/nix/shell.nix:8`](../../tools/nix/shell.nix#L8 "linuxOnly")).

It sets `NONOS_IN_FLAKE`, the paths of the pinned Zig and CMake, and `OVMF` and `OVMF_VARS` for the firmware, so the make targets in `mk/` take these from the flake instead of searching the host (`NONOS_IN_FLAKE`, [`tools/nix/shell.nix:83-89`](../../tools/nix/shell.nix#L83-L89 "NONOS_IN_FLAKE")).

## Hardware virtualization

A QEMU boot uses KVM when `/dev/kvm` opens read and write, on an x86_64 host, and the TCG emulator otherwise (`accel`, [`tools/nonos_qemu/machine.py:26-36`](../../tools/nonos_qemu/machine.py#L26-L36 "accel")). The runner would also pick the macOS hypervisor on an Intel Mac, but the flake does not evaluate on one. Apple silicon runs only arm64 guests in its hypervisor, so an x86_64 NONOS guest is emulated there, and `make doctor` says so (`boot_notes`, [`tools/nonos_need/__init__.py:116`](../../tools/nonos_need/__init__.py#L116 "Apple silicon")). Under TCG the runner gives each guest CPU its own host thread.

## See also

- [The Nix flake](nix-flake.md)
- [Make targets](make-targets.md)
- [Reproducible builds](reproducible-builds.md)
- [Host tools](host-tools.md)
- [Architectures](../architectures/README.md)
- [Requirements to run NONOS](../install/requirements.md)
