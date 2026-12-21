# capsule_driver_vmware_svga

## Role

`capsule_driver_vmware_svga` drives the SVGA II display adapter (PCI 15ad:0405): those of VMware Workstation, Fusion and those of ESXi, the VMSVGA of VirtualBox, and QEMU `vmware-svga`; and the VBoxSVGA of VirtualBox, the same registers under 80ee:beef with its BARs in the order of VirtualBox ([`userland/capsule_driver_vmware_svga/src/constants/pci.rs:17-25`](src/constants/pci.rs#L17-L25 "VBOXSVGA_DEVICE_ID")).
It sets the mode, keeps the surface of the compositor, copies what the compositor drew into the framebuffer and asks the host to redraw it. The compositor reaches it over the display wire, as it reaches virtio-gpu and bga, served by the shared `nonos_gfx_serve` ([`userland/capsule_driver_vmware_svga/src/setup/sequence.rs:54`](src/setup/sequence.rs#L54 "Server::new")).

```text
compositor --NVGP display wire (CAPS, MODES, STATE, SURFACE, FLUSH, MODE_SET)--> driver.vmware_svga0
    |                                                                |
    | draws into the shared surface                                  | copy into VRAM (BAR1)
    v                                                                v
kernel surface registry                                SVGA_CMD_UPDATE in the FIFO (BAR2)
```

## Devices taken and refused

| Ids | Ports | Framebuffer | FIFO | Source |
|---|---|---|---|---|
| 15ad:0405 | BAR 0, I/O | BAR 1, memory | BAR 2, memory | [`userland/capsule_driver_vmware_svga/src/constants/pci.rs:35-36`](src/constants/pci.rs#L35-L36 "VMWARE_LAYOUT") |
| 80ee:beef | BAR 1, I/O | BAR 0, memory | BAR 2, memory | [`userland/capsule_driver_vmware_svga/src/constants/pci.rs:37-38`](src/constants/pci.rs#L37-L38 "VBOX_LAYOUT") |

Discovery reads at most 128 records and takes the first PCI function whose BAR kinds match its layout ([`userland/capsule_driver_vmware_svga/src/discover.rs:24`](src/discover.rs#L24 "MAX_DEVICES"), [`userland/capsule_driver_vmware_svga/src/discover.rs:45-55`](src/discover.rs#L45-L55 "BAR_KIND_PIO")). VBoxVGA carries 80ee:beef with no port window and is left alone; SVGA3 (15ad:0406) is not matched ([`userland/capsule_driver_vmware_svga/src/constants/pci.rs:20-23`](src/constants/pci.rs#L20-L23 "VBoxVGA"), [`userland/capsule_driver_vmware_svga/src/constants/pci.rs:41-47`](src/constants/pci.rs#L41-L47 "layout_of")).

## Spawn and authority

The kernel spawns it only where the inventory holds a `DisplayVmwareSvga` function with its port BAR in I/O space ([`src/userspace/init/spawn_plan/vm/display.rs:24-37`](../../src/userspace/init/spawn_plan/vm/display.rs#L24-L37 "DisplayVmwareSvga"), [`src/hardware/inventory/classify_device.rs:44-46`](../../src/hardware/inventory/classify_device.rs#L44-L46 "svga_ports")), as `driver.vmware_svga0` on service port 4280, reply port 4281 ([`src/hardware/vmware_svga_capsule/spawn.rs:35-38`](../../src/hardware/vmware_svga_capsule/spawn.rs#L35-L38 "SERVICE_PORT")). It is second in the display list the compositor tries, and the kernel holds each display driver to the compositor ([`src/services/registry/displays.rs:17-31`](../../src/services/registry/displays.rs#L17-L31 "driver.vmware_svga0")). The broker scopes its claims to the two ids ([`src/hardware/broker/scope_rows.rs:65`](../../src/hardware/broker/scope_rows.rs#L65 "SVGA")).

`IPC`, `Memory`, `GraphicsSurfaceCreate`, `Driver`, `DeviceEnum`, `Mmio`, `Pio`; no `Dma`, as the adapter never reads guest memory on this path, and no `Irq` ([`src/hardware/vmware_svga_capsule/spawn.rs:55-64`](../../src/hardware/vmware_svga_capsule/spawn.rs#L55-L64 "requested_caps")). `CAPSULE_REQUIRED_CAPS = 0x139018`, `CAPSULE_OPTIONAL_CAPS = 0x100` ([`tools/nix/capsules.json:3207-3208`](../../tools/nix/capsules.json#L3207-L3208 "required_caps")).

## Bring-up, in order

1. Claim and a port grant of at least 2 ports on the port BAR; registers are reached by writing the number to the index port, then using the value port ([`userland/capsule_driver_vmware_svga/src/setup/claim.rs:22-33`](src/setup/claim.rs#L22-L33 "port_count"), [`userland/capsule_driver_vmware_svga/src/regs/svga.rs:33-41`](src/regs/svga.rs#L33-L41 "INDEX_PORT")).
2. Write `SVGA_ID_2` (0x90000002) to `ID` and read it back; any other answer is not SVGA II ([`userland/capsule_driver_vmware_svga/src/init/negotiate.rs:23-29`](src/init/negotiate.rs#L23-L29 "SVGA_ID_2")).
3. Save the firmware mode registers, to put back when the handles drop ([`userland/capsule_driver_vmware_svga/src/setup/restore.rs:35-51`](src/setup/restore.rs#L35-L51 "restore")).
4. Map the FIFO: `MEM_SIZE`, capped at the BAR and rounded down to 4 KiB ([`userland/capsule_driver_vmware_svga/src/setup/sequence.rs:40-43`](src/setup/sequence.rs#L40-L43 "fifo_len")). Lay it out as Linux vmwgfx does: registers first, the ring from at least 4096 bytes in, at least 10 KiB long, `CONFIG_DONE` dropped while the words change ([`userland/capsule_driver_vmware_svga/src/constants/fifo.rs:28-31`](src/constants/fifo.rs#L28-L31 "MIN_RING"), [`userland/capsule_driver_vmware_svga/src/fifo/configure.rs:30-51`](src/fifo/configure.rs#L30-L51 "CONFIG_DONE")).
5. Choose the mode: the 32-bit mode firmware enabled if it fits `MAX_WIDTH`, `MAX_HEIGHT` and `VRAM_SIZE`, else 1024x768, then 800x600, then 640x480 ([`userland/capsule_driver_vmware_svga/src/constants/mode.rs:17-21`](src/constants/mode.rs#L17-L21 "FALLBACK_MODES"), [`userland/capsule_driver_vmware_svga/src/screen/mode.rs:29-38`](src/screen/mode.rs#L29-L38 "choose")).
6. Set it: width, height, 32 bpp, `ENABLE`; read back size and enable, then the pitch (at least 4 bytes per pixel) and the frame offset ([`userland/capsule_driver_vmware_svga/src/init/mode.rs:39-52`](src/init/mode.rs#L39-L52 "BYTES_PER_LINE")).
7. Map the framebuffer BAR from its start for `VRAM_SIZE`, capped at the BAR and rounded down to 4 KiB, so a later mode set finds its frame mapped; the offset plus pitch times height must lie inside ([`userland/capsule_driver_vmware_svga/src/setup/sequence.rs:49-53`](src/setup/sequence.rs#L49-L53 "fb_len"), [`userland/capsule_driver_vmware_svga/src/display/svga.rs:66-70`](src/display/svga.rs#L66-L70 "laid_inside")).
8. Register `driver.vmware_svga0` on port 4280; a refusal gives the adapter back in the firmware mode and exits 3 ([`userland/capsule_driver_vmware_svga/src/announce.rs:24-46`](src/announce.rs#L24-L46 "EXIT_UNANNOUNCED")).

A failing step drops the handles, which write back the firmware mode while the ports are still granted, then unmap both windows, release the port grant and the claim ([`userland/capsule_driver_vmware_svga/src/handles.rs:60-71`](src/handles.rs#L60-L71 "restore")).

## Interface

The display wire through the shared server; requests up to 256 bytes, replies up to 280 ([`userland/capsule_driver_vmware_svga/src/serve.rs:32-33`](src/serve.rs#L32-L33 "256 bytes")).

| Op | What the adapter does | Source |
|---|---|---|
| `CAPS` | kind SVGA II (3), one output, `MODE_SET` with `MODE_RANGE` to the maximum, the budget VRAM holds, no cursor | [`userland/capsule_driver_vmware_svga/src/display/describe.rs:24-37`](src/display/describe.rs#L24-L37 "MODE_RANGE") |
| `MODES` | the mode shown (preferred), then 1024x768, 800x600 and 640x480 where they fit | [`userland/capsule_driver_vmware_svga/src/display/modes.rs:26-42`](src/display/modes.rs#L26-L42 "PREFERRED") |
| `STATE` | the mode; one lost (a guest VGA reset, another writer) is set again, the generation moves, answered LOST | [`userland/capsule_driver_vmware_svga/src/display/health.rs:30-41`](src/display/health.rs#L30-L41 "LOST") |
| `SURFACE`, `FLUSH` | each rectangle copied into VRAM at the pitch, fenced, then `SVGA_CMD_UPDATE` per rectangle inside the mode | [`userland/capsule_driver_vmware_svga/src/display/copy.rs:31-49`](src/display/copy.rs#L31-L49 "ETIMEDOUT") |
| `MODE_SET` | a mode the mapping holds, its pitch held to the mapping; the old mode put back otherwise | [`userland/capsule_driver_vmware_svga/src/display/show.rs:26-43`](src/display/show.rs#L26-L43 "EINVAL") |
| `CURSOR` | `ENOSYS` | [`userland/capsule_driver_vmware_svga/src/display/wire.rs:49-51`](src/display/wire.rs#L49-L51 "ENOSYS") |

Errors: -22 a mode or rectangle that does not fit, -38 no cursor, -110 a FIFO that stayed full or whose indices left the ring ([`userland/nonos_gfx_wire/src/errno.rs:34-38`](../nonos_gfx_wire/src/errno.rs#L34-L38 "ETIMEDOUT")). The first sender to take a primary owns it (the server rule).

## FIFO path and bounds

An update is 5 words: `CMD_UPDATE`, x, y, width, height ([`userland/capsule_driver_vmware_svga/src/fifo/update.rs:36-37`](src/fifo/update.rs#L36-L37 "CMD_UPDATE")). Free space holds one word back so a full ring never reads as empty ([`userland/capsule_driver_vmware_svga/src/fifo/space.rs:20-27`](src/fifo/space.rs#L20-L27 "free_bytes")).
A full ring is waited on for at most 100 ms, writing `SYNC` and yielding between looks; past that the update is dropped and the next frame redraws it ([`userland/capsule_driver_vmware_svga/src/constants/fifo.rs:33-34`](src/constants/fifo.rs#L33-L34 "SPACE_WAIT_MS"), [`userland/capsule_driver_vmware_svga/src/fifo/update.rs:38-51`](src/fifo/update.rs#L38-L51 "mk_yield")).
Words go in one at a time, `NEXT_CMD` checked on every word to be aligned and inside the ring, so a wrapped command is never seen half written ([`userland/capsule_driver_vmware_svga/src/fifo/push.rs:32-50`](src/fifo/push.rs#L32-L50 "NEXT_CMD")).

## Serve loop, consent strip and exit

The loop wakes at least every 500 ms so the server sees a silent owner ([`userland/capsule_driver_vmware_svga/src/serve.rs:28-29`](src/serve.rs#L28-L29 "WATCH_MS")).
Each turn it asks `mk_consent_band` for the consent strip the kernel paints over the screen, writes its rows into the framebuffer and has the host redraw them; frames are cut at the strip while it shows, and the rows are copied from the shadow again when it ends ([`userland/capsule_driver_vmware_svga/src/display/band.rs:16-22`](src/display/band.rs#L16-L22 "consent strip"), [`userland/capsule_driver_vmware_svga/src/display/band.rs:41-64`](src/display/band.rs#L41-L64 "mk_consent_band")).
A frame from sender 0 that is a DGON naming this device ends the driver; any other frame from sender 0 is dropped ([`userland/capsule_driver_vmware_svga/src/turn.rs:32-38`](src/turn.rs#L32-L38 "Turn::End")). On DGON the compositor gets one `LEAVING` notice and the driver exits `EXIT_ABSENT` (2) without touching the device ([`userland/capsule_driver_vmware_svga/src/gone.rs:17-35`](src/gone.rs#L17-L35 "LEAVING")).

| Code | Meaning | Source |
|---|---|---|
| 1 | heap init failed | [`userland/capsule_driver_vmware_svga/src/main.rs:44`](src/main.rs#L44 "EXIT_HEAP_INIT") |
| 2 | no adapter, nothing claimed; or the adapter left (DGON) | [`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT") |
| 3 | the service name was refused | [`userland/capsule_driver_vmware_svga/src/announce.rs:25`](src/announce.rs#L25 "EXIT_UNANNOUNCED") |
| 6 | every attempt failed within the shared 10000 ms budget | [`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS") |

## Images and testing

Built in by `nonos-capsule-driver-vmware-svga`, carried by `microkernel-driver-vmware-svga` and `microkernel-full-gui` ([`Cargo.toml:785-789`](../../Cargo.toml#L785-L789 "microkernel-driver-vmware-svga"), [`Cargo.toml:1274-1305`](../../Cargo.toml#L1274-L1305 "microkernel-full-gui")).
`userland/vmware_svga_proofs` includes the shipping source by path, replaces only the port pair under `regs` with a model of the adapter and the display pool, and drives the shared wire server as the compositor does ([`userland/vmware_svga_proofs/src/lib.rs:17-41`](../vmware_svga_proofs/src/lib.rs#L17-L41 "model of the adapter")).

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No resize from host hints yet (unit D 10 brings the hints), no hardware cursor, no SVGA3D, no GMR or screen objects, no SVGA3 (15ad:0406).
