# capsule_boot_splash

## Role

`capsule_boot_splash` is the first visual userland client after handoff. It
waits for the compositor ([`ready.rs:26`](src/ready.rs#L26 "wait_compositor")),
paints a fullscreen boot splash ([`show.rs:37`](src/show.rs#L37 "raise")), shows
attestation detail while D is toggled on ([`keys.rs:31`](src/keys.rs#L31 "detail_on")),
waits for the desktop shell to register plus a one-second settle
([`interact.rs:42`](src/interact.rs#L42 "desktop_up_at"),
[`dwell.rs:25`](src/dwell.rs#L25 "SETTLE_MS")), and exits so the desktop fleet can
take over ([`main.rs:43`](src/main.rs#L43 "mk_exit")); `MAX_DWELL_MS` caps the wait
at 30 s while the detail view is off
([`dwell.rs:26-33`](src/dwell.rs#L26-L33 "MAX_DWELL_MS")). The page is
[System apps and services](../../docs/using/apps.md).

```text
boot_splash -> compositor -> driver.virtio_gpu
      |
      `-> input_router for optional detail toggle
```

## Microkernel contract

- `MkIpcCall` talks to compositor and input-router services
  ([`display.rs:33`](src/display.rs#L33 "ipc_call"), [`input.rs:39`](src/input.rs#L39 "ipc_call")).
- `MkIpcRecvFrom` receives key events into a 64-byte buffer
  ([`interact.rs:55`](src/interact.rs#L55 "ipc_recv_from")).
- `MkMmap`, `MkSurfaceRegister`, `MkSurfaceShare`, `MkSurfaceRelease` and
  `MkMunmap` own the temporary splash surface; the compositor maps and
  presents it ([`surface.rs:28-49`](src/surface.rs#L28-L49 "mmap_fresh"),
  [`show.rs:60-65`](src/show.rs#L60-L65 "give_back")).
- `MkServiceLookup` finds the compositor, the input router and the shell
  ([`ready.rs`](src/ready.rs#L28 "lookup"), [`run.rs:35`](src/run.rs#L35 "lookup"),
  [`interact.rs:42`](src/interact.rs#L42 "lookup")).
- `MkAttestStatus` reads the boot attestation status ([`run.rs:28`](src/run.rs#L28 "attest_status_into")).
- `MkTimeMonotonic` (`mk_uptime_ms`), `MkYield`, and `MkExit` bound runtime and exit
  ([`interact.rs:37`](src/interact.rs#L37 "mk_uptime_ms"), [`interact.rs:67`](src/interact.rs#L67 "mk_yield")).

## Nothing of the firmware

The splash paints its whole canvas: a wash over every pixel first, then
the title of NONOS, the attestation panel, the warning row and the status
line, laid out for the canvas ([`canvas.rs:38-45`](src/canvas.rs#L38-L45 "draw"),
[`layout_fit.rs:30`](src/layout_fit.rs#L30 "layout")). No firmware or vendor logo is
kept or drawn. The compositor holds its first frame until a client has placed a
layer or 3000 ms have passed, so the boot shows no flash of the screen of the
firmware ([`first_frame_rule.rs`](../compositor/src/display/first_frame_rule.rs#L25 "splash")).

## The attestation panel

Each line says what this boot recorded, from MkAttestStatus, and nothing
else ([`attest_lines.rs:44`](src/attest_lines.rs#L44 "lines")):

| line | from | says |
|---|---|---|
| bootloader | `secure_boot` | `secure boot verified`, or `secure boot off` |
| kernel | `kernel_sig_ok`, the ed25519 of the loader check | `ed25519 verified`, or `signature not verified` |
| capsules | `zk_verified` | `zk attested` (STARK), `path only (development)` (Merkle path alone), or `not attested` |

The verdict under them is `ATTESTED` only when the signature of the kernel and
the STARK both held, and `UNVERIFIED` otherwise
([`attest_lines.rs:68`](src/attest_lines.rs#L68 "verdict")); secure boot has its own
line, since a test machine may run without it. With no record every line
reads `not reported` and the verdict `NO RECORD`
([`attest_lines.rs:50`](src/attest_lines.rs#L50 "NO"), [`look.rs:43`](src/look.rs#L43 "rc")).
A development image shows `path only (development)` and `UNVERIFIED`.

## Without an IOMMU

When the kernel marks `BOOT_DMA_UNCONFINED` in the header of MkProcStat (the
no-IOMMU posture), the splash draws `device DMA not confined by hardware`
in red, in a row the layout keeps between the panel and the status line
whether or not it is drawn (`src/dma.rs`, `src/warning.rs`, `src/layout.rs`).
MkProcStat needs no capability.

## A canvas that changes size

The compositor can move from the firmware framebuffer to a GPU driver at
another size while the splash is up (seen on QEMU: 1280x800 to 1920x1080,
[`follow.rs`](src/follow.rs#L18 "QEMU")). The splash asks DISPLAY_INFO again every
250 ms ([`follow.rs:26`](src/follow.rs#L26 "CHECK_MS")), and on a new size draws itself
afresh at that size and submits it at the same depth, so the compositor swaps it in
before the old surface is given back ([`run.rs:41-43`](src/run.rs#L41-L43 "raise")).
It redraws at most four times ([`follow.rs:28`](src/follow.rs#L28 "MAX_REDRAWS")), and its
time on screen carries across a redraw ([`follow.rs:44`](src/follow.rs#L44 "start")).
Proofs: [boot_splash_proofs](../boot_splash_proofs/README.md).

## Authority

`CAPSULE_REQUIRED_CAPS := 0x1018`: IPC, Memory and GraphicsSurfaceCreate
([Capsule.mk](Capsule.mk#L20 "CAPSULE_REQUIRED_CAPS"),
[`caps.toml:9-18`](../../abi/caps.toml#L9-L18 "IPC")). Debug (`0x100`) is optional
([Capsule.mk](Capsule.mk#L22 "CAPSULE_OPTIONAL_CAPS")). It does not request the display
query, network, filesystem, crypto, hardware broker, DMA, PIO, IRQ or admin authority.

## Persistence

The capsule writes no files and holds no persistent state. It paints only into
its own temporary surface and releases that surface before exit
([`run.rs:53-54`](src/run.rs#L53-L54 "give_back")).

## Build

`make nonos-mk-boot-splash`; sign with `make nonos-mk-boot-splash-sign`
([`capsule.mk:254`](../../nonos-mk/capsule.mk#L254 "nonos"),
[`capsule.mk:363`](../../nonos-mk/capsule.mk#L363 "sign")).
The kernel mirror is `src/userspace/capsule_boot_splash`
([Capsule.mk](Capsule.mk#L23 "CAPSULE_KERNEL_MIRROR")).

## Evidence status

The trust set is committed
([`boot_splash.zk_trailer.bin`](../../nonos-data/trust/capsules/boot_splash.zk_trailer.bin)).
The proofs in [boot_splash_proofs](../boot_splash_proofs/README.md) hold the pure parts;
the drawing on a booted screen depends on a QEMU or hardware boot.
