# capsule_driver_bootfb: surface, wire, operation and release

What the capsule implements today, its wire format, state ownership,
operating rules, release target and evidence, checklists and verification.

## Current implemented surface

`Fb::new` (the checked mapping), `Fb::copy_in`, `describe::{caps, mode,
state}`, and `BootFb`, the `nonos_gfx_serve::Display` the capsule serves.
`bring_up::bring_up` runs the order of the kernel on the boot framebuffer record
(lead L31: firmware bus 5 device 0x0001, or on aarch64 C device-tree
simple-framebuffer node, bus 4 device 4 with aux 0; class display 0x0030, one prefetchable
MMIO bar from the page of the first pixel to the end of the last row, aux the first
pixel offset): `driver.bootfb0` announced, the claim, `mk_boot_framebuffer`
24-byte mode (`geometry::decode`), bar 0 mapped; any failure releases the
claim. Three-byte pixels are refused with one line. It runs over the
`firmware::Firmware` trait; the binary is `libc_firmware::Libc`
(`mk_service_register` of `driver.bootfb0` on port 4572, `mk_device_claim`,
`mk_boot_framebuffer`, `mk_mmio_map` of bar 0 write-combined), found by
`discover::find` and served by `serve::run`.

## Wire format

```text
compositor --NVGP v1--> driver.bootfb0 (planned)
                          | nonos_gfx_serve::Server
                          v
            shadow (ARGB8888) --copy, in the layout of the panel--> framebuffer
```

## State ownership

The capsule owns the framebuffer mapping while it serves and the primary
the server allocates; the kernel stops writing the framebuffer while the
capsule holds its claim.

## Operating rules

No mode setting: the mode of the firmware is the only one. Every copy is
fenced before FLUSH answers.

## Release target

Every lane where no other display driver answers shows
`[DISPLAY] driver.bootfb0`; an NVIDIA or unknown GPU keeps its desktop.

## Release evidence

`bootfb_proofs` passing; the boot of the project on a GOP-only machine.

## Release checklist

- [x] Capsule crate (binary `driver_bootfb`).
- [x] `Capsule.mk`, marked not in the image.
- The boot framebuffer record of the kernel, `MkBootFramebuffer` and the L79
  hand-off on main (a separate branch today).
- Feature, mirror, scope row (a firmware-bus match), inventory and spawn
  entries, once they are.
- release keys for the slug `driver.bootfb`.

## Verification

```sh
cd userland/bootfb_proofs
RUST_TEST_THREADS=1 cargo test --release --config profile.release.overflow-checks=true
cargo clippy --release --all-targets -- -D warnings
```
