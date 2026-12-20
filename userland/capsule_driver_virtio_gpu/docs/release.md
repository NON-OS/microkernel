# capsule_driver_virtio_gpu: release and real bring-up

The release target, evidence and checklist, and what a real bring-up has to confirm.

## Release target

The target chain is:

```text
driver.virtio_gpu0 -> compositor -> wm/toolkit/apps
```

The controlq commands GET_DISPLAY_INFO, RESOURCE_CREATE_2D, ATTACH_BACKING,
SET_SCANOUT, TRANSFER_TO_HOST_2D and RESOURCE_FLUSH are posted. What is left is
a QEMU virtio-gpu scanout validation on a booted image.

## Release evidence

Release evidence requires a QEMU `virtio-gpu-pci` boot, signed capsule spawn,
successful display-info controlq response, a bounded 2D resource flush to
scanout 0, and compositor presentation through the display runtime.

## Release checklist

- Capsule builds with zero warnings.
- Static gates confirm brokered MMIO/PIO/DMA authority and endpoint.
- Kernel profile `microkernel-driver-virtio-gpu` resolves signed artifacts.
- QEMU controlq GET_DISPLAY_INFO validation passes.
- QEMU resource flush validation presents visible pixels.

## Real bring-up checklist

Proved on the host, without a device: the capability parse and the steps of
the shared transport (`userland/virtio_transport_proofs`), and the handshake,
the features taken, the control queue (a timed-out command reset, never run
with the bytes of the next command) and its wire formats, the device configuration
offsets, the doorbell bound, Bus Master only after the reset and the queue
and never on a refusal, the scanout mode, the answers of the server, the
recovery from a stall on the same surfaces or to `Down` with nothing released,
the recoveries in a row bounded, a probe stall at bring-up still ending in the
outputs taken, and the reset-before-release orders
(`userland/virtio_gpu_proofs`). Only a boot shows
the rest. Under QEMU q35, confirm both ways:

- Without an IOMMU (the default `virtio-vga`, which QEMU builds modern-only,
  1af4:1050): the driver binds modern; the
  mode is set at QEMU_XRES x QEMU_YRES; the display query reports the real
  scanout count; the requested resolutions of the compositor are set; with
  `edid=on` the EDID preferred mode is what HiDPI negotiation picks.
- With the IOMMU lane (`-device intel-iommu` with `QEMU_IOMMU_OPTS`, and the
  device with `QEMU_IOMMU_VIRTIO`, i.e. `iommu_platform=on,disable-legacy=on`;
  see mk/10-qemu.mk) (`virtio-vga` made modern-only, 0x1050, structures in a BAR
  beside the framebuffer): the driver binds modern, with no claim and refusal
  loop; the scanout and capset counts are real numbers, not 0xFFFFFFFF; mode
  set, the compositor resolutions and the EDID preferred mode work as above;
  with `virtio-vga-gl` VirGL comes up; the VT-d log shows no DMA fault.
- A device that cannot come up: at most seven attempts, one
  `driver.virtio_gpu0: device present, bring-up failed` line, exit 6, and
  the compositor falls back to GOP. No virtio-gpu at all: exit 2 at once.
- A device that stalls once the desktop is up: a `recovering (try 1 of 3)`
  line, then `recovered in place, same surface`, and the desktop presents
  again; one that never answers again: three tries, then `down`, the last
  frame stays, the capsule does not exit and the VT-d log shows no fault. One
  that stalls again within 30 s of each recovery: `down` after the third.
