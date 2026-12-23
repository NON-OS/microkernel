# capsule_driver_bootfb

Status: not in the image. The broker side is on main: the boot framebuffer is published as a firmware-bus display device at boot and `MkBootFramebuffer` answers its mode ([`src/kernel_core/init/entry/microkernel_init.rs:89`](../../src/kernel_core/init/entry/microkernel_init.rs#L89 "register_boot_framebuffer"), [`src/syscall/abi/registry/mk2.rs:48`](../../src/syscall/abi/registry/mk2.rs#L48 "MkBootFramebuffer")).
What is missing is the capsule side of the kernel: `Capsule.mk` names the feature `nonos-capsule-driver-bootfb` and the mirror `src/hardware/bootfb_capsule`, neither of which exists yet, and it still sets `CAPSULE_NOT_IN_IMAGE` ([`userland/capsule_driver_bootfb/Capsule.mk:11`](Capsule.mk#L11 "CAPSULE_FEATURE"), [`userland/capsule_driver_bootfb/Capsule.mk:27`](Capsule.mk#L27 "CAPSULE_KERNEL_MIRROR"), [`userland/capsule_driver_bootfb/Capsule.mk:36`](Capsule.mk#L36 "CAPSULE_NOT_IN_IMAGE")).
Nothing spawns it, so no image carries it.

## Role

The boot framebuffer as a display driver of its own (PLAN G 5): the linear framebuffer firmware left (UEFI GOP on x86, a device tree `simple-framebuffer` on aarch64) served on the display wire at its one mode, so the compositor holds no device memory at all ([`userland/capsule_driver_bootfb/src/record.rs:17-22`](src/record.rs#L17-L22 "simple-framebuffer")).
It is served through `nonos_gfx_serve` ([`userland/capsule_driver_bootfb/src/main.rs:68`](src/main.rs#L68 "Server::new")) as `driver.bootfb0` on service port 4572, reply port 4573 ([`userland/capsule_driver_bootfb/Capsule.mk:13-14`](Capsule.mk#L13-L14 "CAPSULE_SERVICE_ENDPOINT")).
It is the last name in the display list the compositor tries, the fallback for any GPU no other driver takes ([`src/services/registry/displays.rs:36-38`](../../src/services/registry/displays.rs#L36-L38 "driver.bootfb0")).

```text
compositor --NVGP v1--> driver.bootfb0
                          | nonos_gfx_serve::Server
                          v
            shadow (ARGB8888) --copy, in the layout of the panel--> framebuffer
```

## The record it takes

Discovery lists at most 64 display-class records and takes the first that passes `boot_fb` ([`userland/capsule_driver_bootfb/src/discover.rs:26-32`](src/discover.rs#L26-L32 "MAX_DEVICES")):

| Field | Value | Source |
|---|---|---|
| Bus, device | firmware bus 5, device 0x0001 (x86); or device-tree bus 4, device 4 (aarch64) | [`userland/capsule_driver_bootfb/src/record.rs:28-33`](src/record.rs#L28-L33 "FDT_FRAMEBUFFER") |
| Class, vendor | 0x0030 display, vendor 0, at least one bar | [`userland/capsule_driver_bootfb/src/record.rs:59`](src/record.rs#L59 "CLASS_DISPLAY") |
| Bar 0 | MMIO, prefetchable, page-aligned base, aux (first pixel offset) below 4096 bytes and below the size | [`userland/capsule_driver_bootfb/src/record.rs:60-63`](src/record.rs#L60-L63 "BAR_FLAG_PREFETCH") |

The kernel publishes that record from the page of the first pixel to the end of the last row, prefetchable, with the pixel offset in aux ([`src/hardware/broker/bootfb/register.rs:49-61`](../../src/hardware/broker/bootfb/register.rs#L49-L61 "BAR_FLAG_PREFETCH")).
Only the process serving `driver.bootfb0` may hold the claim ([`src/hardware/broker/claim/hold_rule.rs:63-69`](../../src/hardware/broker/claim/hold_rule.rs#L63-L69 "BOOTFB_SERVICE")).

## Authority

Required mask `0x39018`: `IPC`, `Memory`, `GraphicsSurfaceCreate`, `DeviceEnum`, `Driver`, `Mmio`; no `Dma`, since only the CPU touches the framebuffer; `0x100` (debug) optional ([`userland/capsule_driver_bootfb/Capsule.mk:15-26`](Capsule.mk#L15-L26 "CAPSULE_REQUIRED_CAPS")).

## Bring-up, in order

1. Register `driver.bootfb0` on port 4572; an `EEXIST` (-17) from the spawn counts as done ([`userland/capsule_driver_bootfb/src/libc_firmware.rs:30-43`](src/libc_firmware.rs#L30-L43 "EEXIST")).
2. Claim the record. -1 (`EPERM`) means a GPU driver has the scanout, final for the boot ([`userland/capsule_driver_bootfb/src/libc_firmware.rs:45-48`](src/libc_firmware.rs#L45-L48 "EPERM")).
3. Read the 24-byte mode: width, height, stride, format, offset, physical size ([`userland/capsule_driver_bootfb/src/geometry.rs:17-21`](src/geometry.rs#L17-L21 "phys_mm"), [`src/hardware/broker/bootfb/rule.rs:22-23`](../../src/hardware/broker/bootfb/rule.rs#L22-L23 "INFO_LEN")). The kernel answers only the holder ([`src/hardware/broker/bootfb/info.rs:40-42`](../../src/hardware/broker/bootfb/info.rs#L40-L42 "NotHolder")).
4. Accept format 3 (BGRX, blue first), 2 (RGBX, red first) or 4 (XRGB2101010, ten bits a channel); 0 and 1, three-byte pixels, are refused with one line and the console keeps the screen ([`userland/capsule_driver_bootfb/src/geometry.rs:50-57`](src/geometry.rs#L50-L57 "layout_of"), [`userland/capsule_driver_bootfb/src/bring_up.rs:41-44`](src/bring_up.rs#L41-L44 "three-byte")).
5. The mode offset must equal the aux of the record ([`userland/capsule_driver_bootfb/src/bring_up.rs:46-48`](src/bring_up.rs#L46-L48 "Why::Shape")).
6. Map bar 0 write-combined, whole or not at all ([`userland/capsule_driver_bootfb/src/libc_firmware.rs:61-66`](src/libc_firmware.rs#L61-L66 "MK_MMIO_MAP_WC")).
7. Check the mode against the mapping: width and height above 0, stride at least 4 bytes per pixel, the last row inside the range, base and stride 4-byte aligned ([`userland/capsule_driver_bootfb/src/fb.rs:57-66`](src/fb.rs#L57-L66 "is_multiple_of")).
8. Zero every row, so nothing a previous driver drew is shown again ([`userland/capsule_driver_bootfb/src/fb_wipe.rs:25-36`](src/fb_wipe.rs#L25-L36 "wipe")).

Any failure after the claim releases it ([`userland/capsule_driver_bootfb/src/bring_up.rs:31-36`](src/bring_up.rs#L31-L36 "fw.release")). While the claim is held the kernel stops drawing on the framebuffer ([`src/hardware/broker/bootfb/hold.rs:17-20`](../../src/hardware/broker/bootfb/hold.rs#L17-L20 "kernel stops")).

## Interface

The wire is NVGP v1 through the shared server core: requests at most 256 bytes, reply bodies at most 252 ([`userland/nonos_gfx_wire/src/header.rs:28-30`](../nonos_gfx_wire/src/header.rs#L28-L30 "MAX_REPLY_BODY"), [`userland/capsule_driver_bootfb/src/serve.rs:35-36`](src/serve.rs#L35-L36 "256 bytes")). What the driver answers:

| Request | Answer | Source |
|---|---|---|
| CAPS | kind 6 (`BOOT_FB`), 1 output, no flags, surface budget width x height x 4 bytes | [`userland/capsule_driver_bootfb/src/describe.rs:26-37`](src/describe.rs#L26-L37 "BOOT_FB") |
| MODES | the one mode, preferred, current and from the device | [`userland/capsule_driver_bootfb/src/describe.rs:39-41`](src/describe.rs#L39-L41 "PREFERRED") |
| STATE | that mode scanning out, generation 1; LOST, generation 2, once gone | [`userland/capsule_driver_bootfb/src/describe.rs:44-52`](src/describe.rs#L44-L52 "SCANNING_OUT") |
| MODE_SET | the current size only, as a full flush; any other is `EINVAL` | [`userland/capsule_driver_bootfb/src/display.rs:55-59`](src/display.rs#L55-L59 "EINVAL") |
| FLUSH | rectangles copied from the shadow, red and blue swapped for red first, each pixel repacked for ten bits, then a store fence; `ENXIO` once gone | [`userland/capsule_driver_bootfb/src/display.rs:61-69`](src/display.rs#L61-L69 "ENXIO"), [`userland/capsule_driver_bootfb/src/copy_in.rs:25-40`](src/copy_in.rs#L25-L40 "copy_rects") |
| CURSOR | `ENOSYS` | [`userland/capsule_driver_bootfb/src/display.rs:71-73`](src/display.rs#L71-L73 "ENOSYS") |

## Serve loop and loss of the scanout

The loop wakes at least every 500 ms ([`userland/capsule_driver_bootfb/src/serve.rs:32`](src/serve.rs#L32 "WATCH_MS")).
On every wake it asks `MkBootFramebuffer`; any answer but 24 bytes means a GPU driver claim took the scanout ([`userland/capsule_driver_bootfb/src/libc_scanout.rs:26-29`](src/libc_scanout.rs#L26-L29 "holds")).
Then the driver releases its claim once, ignoring -ENODEV, never maps or claims again, tells the compositor once with the `LEAVING` notice, and stays up answering LOST ([`userland/capsule_driver_bootfb/src/loss.rs:31-43`](src/loss.rs#L31-L43 "tell_due"), [`userland/capsule_driver_bootfb/src/serve.rs:41-44`](src/serve.rs#L41-L44 "LEAVING")).
An owner silent for 3000 ms has its pixels scrubbed by the server core ([`userland/nonos_gfx_serve/src/watch.rs:34`](../nonos_gfx_serve/src/watch.rs#L34 "OWNER_SILENCE_MS")).

## Exit codes

| Code | Meaning | Source |
|---|---|---|
| 1 | heap init failed | [`userland/capsule_driver_bootfb/src/main.rs:45`](src/main.rs#L45 "EXIT_HEAP_INIT") |
| 2 | no boot framebuffer record, or the claim refused for good, one line and no retry | [`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT"), [`userland/capsule_driver_bootfb/src/start.rs:27-31`](src/start.rs#L27-L31 "EXIT_ABSENT") |
| 6 | every attempt failed within the shared 10000 ms budget | [`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS") |

The give-up line names the last reason, one of those in `start::why` ([`userland/capsule_driver_bootfb/src/start.rs:33-45`](src/start.rs#L33-L45 "why")).

## Testing

`userland/bootfb_proofs` includes the shipping source by path and drives requests through the same server core every VRAM driver uses, against a framebuffer in host memory ([`userland/bootfb_proofs/src/lib.rs:17-19`](../bootfb_proofs/src/lib.rs#L17-L19 "host memory")).
Its kernel model lists the record, grants the claim only to the `driver.bootfb0` server, gives the mode to the holder only and records every call, so a test sees the order of the bring-up ([`userland/bootfb_proofs/src/tests/firmware_model.rs:17-20`](../bootfb_proofs/src/tests/firmware_model.rs#L17-L20 "order bootfb")).
The broker window and geometry rules are pure and mounted by `kernel_proofs` ([`src/hardware/broker/bootfb/rule.rs:17-18`](../../src/hardware/broker/bootfb/rule.rs#L17-L18 "kernel_proofs")).
No image carries it, so no boot runs it. Not tested in this release.

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

Mode setting, a hardware cursor, framebuffers other than 32-bit ([`userland/capsule_driver_bootfb/src/fb.rs:22-26`](src/fb.rs#L22-L26 "not served")).
