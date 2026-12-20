# capsule_driver_bootfb

Status: not in the image. The capsule builds and `bootfb_proofs` passes,
but the kernel it claims from is not on main: the boot framebuffer record
, `MkBootFramebuffer`  and the hand-off to a GPU
driver are on a separate branch. `Capsule.mk` carries
`CAPSULE_NOT_IN_IMAGE` until they land.

## Role

The boot framebuffer as a display driver of its own (PLAN G 5): the linear
framebuffer firmware left (UEFI GOP on x86, a device tree
`simple-framebuffer` on aarch64) served on the display wire at its one
mode, so the compositor holds no device memory at all. It is served
through `nonos_gfx_serve`; `Capsule.mk` names it (service 4572, reply
4573) but there is no feature or kernel mirror yet, so no image carries
it. `bootfb_proofs` runs it through the wire server against a framebuffer
in host memory.

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

Mode setting, a hardware cursor, framebuffers other than 32-bit.
