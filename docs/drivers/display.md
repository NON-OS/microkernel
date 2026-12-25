# Display

How NONOS puts the desktop on a screen: through the UEFI GOP framebuffer on any machine, through virtio-gpu or the Bochs adapter in a virtual machine, and what it cannot drive.

## Three paths

| Path | Code | Used when |
|---|---|---|
| UEFI GOP framebuffer | the bootloader, `src/kernel_core/init/framebuffer`, the compositor | on every UEFI machine, whenever no virtio GPU driver answers |
| virtio-gpu | `capsule_driver_virtio_gpu`, served as `driver.virtio_gpu0` | a virtio GPU in a virtual machine |
| Bochs BGA | `capsule_driver_bga`, served as `driver.bga0` | The QEMU `-device VGA` or `bochs-display`, in an image built with it (below) |

There is no native driver for an Intel, AMD or NVIDIA GPU. On real hardware the desktop is drawn through the framebuffer the firmware set up before boot.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    L[GOP mode choice] --> K[init_framebuffer]
    K --> C[compositor]
    C -->|no virtio GPU| P[MkSurfacePresent]
    P --> F[GOP framebuffer]
    C -->|driver answers| G[driver.virtio_gpu0]
    G --> S[its scanouts]
    C -->|driver answers| B[driver.bga0]
    B --> V[video memory]
```

The loader makes the GOP mode choice, `init_framebuffer` maps it in the kernel, and the compositor either presents its frames through `MkSurfacePresent` to that framebuffer or hands them over the display wire to the first display driver on the kernel list that has announced itself (`src/services/registry/displays.rs`: virtio-gpu before bga), which shows them.

## Parts

- [The GOP framebuffer, virtio-gpu, Bochs BGA, and a compositor started again](display-paths.md)
- [The boot screen engine of the loader and its serial mirror](display-boot-screens.md)

## What a good boot shows

With the Debug capability granted to the compositor and the driver, the kernel log shows, for virtio-gpu:

- `[GPU-EDID] EDID read: its modes offered`, or `[GPU-EDID] no EDID: the size of the host leads`
- `[GPU-3D] virgl not offered (2d scanout only)` on a 2D device
- `[DISPLAY] gfx lookup: driver.virtio_gpu0`
- `[DISPLAY] on driver.virtio_gpu0 1280x720, canvas 1280x720 at scale 1.00`, at the size the host set

and for bga the same `[DISPLAY]` lines naming `driver.bga0`. None of `control queue stalled`, `down;`, or `[EXIT] ... status 6` should appear. Without Debug only the lines of the kernel itself show (`[FB]`, and `[EXIT]` for a capsule that left).

A driver whose compositor has been silent for 3 s clears its screen (cursor off, every primary scrubbed and shown blank, `nonos_gfx_serve/src/watch.rs`) and says `[DISPLAY] compositor silent 3 s: screen cleared` once for that silence. A compositor the kernel shows alive (ready, running or asleep) is not counted as silent until 10 s: it is only waiting, for a processor or for peers that wait for one, as while many capsules start on one, and its picture stays. A row younger than the silence is another process on a reused pid, and counts as gone. One that is still unheard at 10 s is taken as hung and cleared, with the same line (`nonos_gfx_serve/src/watch_starved.rs`). A black screen with that line is a hung or dead compositor, not a bad frame; the watchdog line of the compositor itself (`[DISPLAY] turn N stuck T ms in ...`) names where it stopped.

On a machine with no Intel graphics function, QEMU among them, the kernel says `[DRIVER-INTEL-DISPLAY] no controller present, not spawned`, and the same for bga where there is no Bochs adapter (`[DRIVER-BGA]`).

The screen: the desktop with the menubar on top and no dock, which no image builds ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")). A Terminal opens centred with the NONOS banner, a fetch block (os, kernel, shell, signed, arch, uptime), the prompt `nonos@nonos ~ %` and the footer of key hints; About opens on its Overview with three ring tiles, the Display tile showing the mode inside its ring. Killing the compositor brings the same picture back once it is started again. `userland/demo_screen_proofs` draws both apps through their own paint code at 1024x768, 1280x720, 1280x800 and 1920x1080 under each driver.

## What is not supported

- Native GPU drivers. AMD and NVIDIA display functions are enumerate-only, and `missing_path` names a `native modeset and scanout driver` for them (`src/hardware/inventory/missing.rs`). Intel graphics goes to `capsule_driver_intel_display`, spawned where the inventory sees the function (`src/userspace/init/spawn_plan/drivers_native_display.rs`) in an image built with `nonos-capsule-driver-intel-display` (the `microkernel-driver-intel-display` profile); it joins the full image with the release seal, and has not been booted on a machine. A monitor plugged back in whose EDID does not read for a second, or lists no mode a plane can show, is lit for a safe monitor of its own, 1024x768 and 640x480 (`display/monitor_safe.rs`), and STATE says `SAFE_MODE` for it. The boot framebuffer driver, `capsule_driver_bootfb`, is in no image: the kernel side it claims from is not on main. There is no mode change after boot, no second display and no hardware acceleration on real machines.
- A GOP without a linear 32-bit framebuffer.
- 3D. The virtio-gpu probe logs whether the host could, and no op uses it.
- Backlight control.

## See also

- [Drivers](README.md)
- [Broker API](broker-api.md)
- [Platform](platform.md)
- [The desktop](../using/desktop.md)
- [Boot handoff and kernel init](../kernel/boot-handoff.md)
- [Support matrix](../hardware/MATRIX.md)
- [UEFI specification](https://uefi.org/specifications)
- [virtio specification](https://docs.oasis-open.org/virtio/virtio/v1.2/virtio-v1.2.html)
