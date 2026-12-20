# capsule_driver_vmware_svga

## Role

`capsule_driver_vmware_svga` drives the SVGA II display adapter (PCI
15ad:0405): those of VMware Workstation, Fusion and those of ESXi, the VMSVGA of VirtualBox,
and QEMU `vmware-svga`; and the VBoxSVGA of VirtualBox, the same registers
under 80ee:beef with its BARs in the order of VirtualBox. It sets the mode, keeps the surface of the compositor,
copies what the compositor drew into the framebuffer and asks the host to
redraw it. The compositor reaches it over the display wire, as it reaches
virtio-gpu and bga, served by the shared `nonos_gfx_serve`.

```text
compositor --NVGP display wire (CAPS, MODES, STATE, SURFACE, FLUSH, MODE_SET)--> driver.vmware_svga0
    |                                                                |
    | draws into the shared surface                                  | copy into VRAM (BAR1)
    v                                                                v
kernel surface registry                                SVGA_CMD_UPDATE in the FIFO (BAR2)
```

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No resize from host hints yet (unit D 10 brings the hints), no hardware
cursor, no SVGA3D, no GMR or screen objects, no SVGA3 (15ad:0406).
