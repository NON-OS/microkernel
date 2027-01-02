# aarch64: build and boot under QEMU

How to build the aarch64 kernel and boot it under QEMU, the aarch64 machine of
nonos-qemu, and the desktop.

## Build and boot under QEMU

```
make nonos-mk-arm
make nonos-mk-arm-run
```

Not tested in this release.

- Outside the shell of the flake, a `nonos-mk-*` target enters `nix develop` first, so these need nothing but Nix (`NONOS_IN_FLAKE`, [`Makefile:164-169`](../../Makefile#L164-L169 "NONOS_IN_FLAKE")).
- `nonos-mk-arm` builds the kernel with `ARM_KERNEL_BUILD_FLAGS` and the `microkernel-core` and `nonos-arch-preview` features, and sets `NONOS_USER_TARGET` so the kernel embeds [capsules](../overview/glossary-boot-root-record.md#capsule) built for `aarch64-nonos-user` (`mk/20-build.mk:856-862`).
- The build signs the embedded manifest with an Ed25519 seed. When the file named by `SIGNING_KEY` does not exist, make writes 32 random bytes there first ([`mk/10-qemu.mk:191-195`](../../mk/10-qemu.mk#L191-L195 "SIGNING_KEY")). That seed is for local images only.
- `nonos-mk-arm-run` boots the ELF with `ARM_QEMU_FLAGS`: `-M virt,gic-version=3 -cpu max -m 512 -nographic -serial mon:stdio -device virtio-rng-pci` ([`mk/20-build.mk:2077-2093`](../../mk/20-build.mk#L2077-L2093 "SIGNING_KEY")). The comment above it gives the reasons: the kernel drives a GICv3 and `virt` defaults to a GICv2, `-cpu max` makes the feature-guarded paths run, and the RNG refuses to seed without an entropy device.

The kernel lands at `target/aarch64-nonos/release/nonos-kernel`. `tools/arm_kernel_report.py` reads it without a cross toolchain and prints its ELF header, segments, section sizes, symbols, the entry path from `_start` to `microkernel_main`, and the capsules built for `aarch64-nonos-user` (`report_entry_path`, [`tools/arm_kernel_report.py:284-299`](../../tools/arm_kernel_report.py#L284-L299 "report_entry_path")).

```
python3 tools/arm_kernel_report.py --fast
```

With no kernel built, it says so, prints `build one with: make nonos-mk-arm` and exits with status 1 (`KERNEL`, [`tools/arm_kernel_report.py:43-47`](../../tools/arm_kernel_report.py#L43-L47 "KERNEL")).

### The aarch64 machine of nonos-qemu

`nonos-qemu --arch aarch64` boots an ESP directory, such as
`target/esp-aarch64`, on QEMU virt with an SMMUv3 and edk2, a virtio GPU at
1920x1080 (or `--size`), a virtio keyboard and tablet, and the serial
console, QMP socket and display modes of the x86_64 machine, so
`tools/nonos-drive` steps it the same way (`tools/nonos_qemu/arm.py`). Each
virtio device reaches memory through the SMMU, which the kernel brings into
service and confines every device with; a virtio device without
ACCESS_PLATFORM is refused under it. It runs under the emulator on an x86_64
host, and natively where the host is arm64 with KVM or the hypervisor
framework.

edk2 drives the virtio GPU without a linear framebuffer, so the loader draws
nothing and the virtio-gpu capsule gives the compositor its screen. With
`--lane gpu=gop-only` the machine has no GPU: edk2 leaves a linear
framebuffer in RAM (`ramfb`), as the firmware of a Mac does ([`arm.py:74`](../../tools/nonos_qemu/arm.py#L74 "devices")).

```
python3 -m unittest tools/nonos_qemu/test_arm.py
```

That test starts the machine on an empty ESP and reads a 1920x1080 frame
back over QMP; it skips where `qemu-system-aarch64` or edk2 for aarch64 is
missing.

### The desktop

```
make nonos-mk-arm-gui-run
make nonos-mk-arm-gui-run ARM_GUI_LANE=gpu=gop-only
```

- `nonos-mk-arm-gui` builds the desktop capsules for `aarch64-nonos-user`, and the virtio-input driver since `virt` has no PS/2, into a kernel with `microkernel-desktop-base` (`ARM_GUI`, [`mk/20-build.mk:1681`](../../mk/20-build.mk#L1681 "ARM_GUI")). `nonos-mk-arm-gui-esp` lays that kernel out with the loader, as [Booting from the NONOS loader](aarch64-loader.md#booting-from-the-nonos-loader) describes, and `nonos-mk-arm-gui-run` boots the ESP with `nonos-qemu`. The desktop does not come up with `-kernel`: a kernel no loader handed over stops at the check of the loader.
- The kernel starts userspace only for a loader its boot-root record names, so the ESP needs a device policy key: scratch keys from `NONOS_SCRATCH_KEYS_ONLY=1 bash nonos-ci/scratch-trust-bootstrap.sh`, in a tree of its own.

With no display driver, the compositor draws through the kernel on the
framebuffer of the firmware and says `[DISPLAY] on GOP framebuffer`
([`prime_gop.rs`](../../userland/compositor/src/setup/prime_gop.rs)). The kernel repacks each pixel
for a ten-bit panel ([`packing.rs`](../../src/kernel_core/init/framebuffer/packing.rs)). The panel console, which draws the
serial lines from the loader on, stops at the first frame of userspace
([`blit.rs:101`](../../src/syscall/dispatch/router/graphics_present/blit.rs#L101 "release")). A device that is absent stops nothing: a driver for
hardware the PCI scan did not find is not spawned, the others exit with `no
device present, not started`, and with no disk the desktop runs from memory.

Booted under QEMU on emulated cores, with the virtio GPU and with `ramfb`
alone, every capsule spawned and the desktop came up. With `ramfb`, a virtio
keyboard and a tablet, the desktop took keys and clicks.
[The USB stick](aarch64-usb.md) boots the same desktop with its disk, keyboard
and tablet on USB.
