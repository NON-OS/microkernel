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
- The build signs the embedded manifest with an Ed25519 seed. When the file named by `SIGNING_KEY` does not exist, make writes 32 random bytes there first ([`mk/10-qemu.mk:176-180`](../../mk/10-qemu.mk#L176-L180 "SIGNING_KEY")). That seed is for local images only.
- `nonos-mk-arm-run` boots the ELF with `ARM_QEMU_FLAGS`: `-M virt,gic-version=3 -cpu max -m 512 -nographic -serial mon:stdio -device virtio-rng-pci` ([`mk/20-build.mk:2079-2095`](../../mk/20-build.mk#L2079-L2095 "SIGNING_KEY")). The comment above it gives the reasons: the kernel drives a GICv3 and `virt` defaults to a GICv2, `-cpu max` makes the feature-guarded paths run, and the RNG refuses to seed without an entropy device.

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

An ESP built with the desktop capsules (`ARM_CAPSULES` naming compositor,
wm, desktop-shell, toolkit, the virtio drivers and the apps) boots on it to
`[INIT] Capsules spawned` with `[KSEC] 4/4 sections mapped as declared`, at
1, 2 and 4 GiB. edk2 drives the virtio GPU without a linear framebuffer, so
the loader draws nothing; the virtio-gpu capsule then holds the device and
the compositor draws the boot splash on its scanout, `[DISPLAY] on
driver.virtio_gpu0 1920x1080` and `[SPLASH] up 1920x1080` on the serial
console. The desktop goes no further on this machine, which attaches no disk
that carries the NONOS store.

```
python3 -m unittest tools/nonos_qemu/test_arm.py
```

That test starts the machine on an empty ESP and reads a 1920x1080 frame
back over QMP; it skips where `qemu-system-aarch64` or edk2 for aarch64 is
missing.

### The desktop

`nonos-mk-arm-gui` builds the desktop base capsules for `aarch64-nonos-user` and a kernel with `microkernel-desktop-base` (`NONOS_USER_TARGET`, [`mk/20-build.mk:1675-1684`](../../mk/20-build.mk#L1675-L1684 "NONOS_USER_TARGET")). `nonos-mk-arm-gui-run` boots it with `ARM_GUI_QEMU_FLAGS`: a virtio GPU, keyboard, tablet and RNG, and 2048 MB ([`mk/20-build.mk:1401-1409`](../../mk/20-build.mk#L1401-L1409 "ARM_GUI_QEMU_FLAGS")). The kernel gets no device tree on this path either, so it uses its 512 MB default rather than the 2048 MB QEMU provides; the list at the end of this page says why. No CI job boots the desktop, and this release has not tested it.

```
make nonos-mk-arm-gui-run
```

Not tested in this release.
