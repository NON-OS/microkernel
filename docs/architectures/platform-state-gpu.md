# Platform state: GPU

Part of [platform state](platform-state.md): what exists of a GPU path, and
what a real one needs.

## GPU

### What exists

- **design.** No log in the tree shows a desktop frame at this commit. Two boots were reported. On the GOP path the splash showed once and froze. On the virtio-gpu path the screen stayed black. The build session owns that fix. The display path is entirely capsules: compositor, window manager, shell, and one driver capsule per device (`virtio_gpu`, `vmware_svga`, `bga`, `intel_display`, `hv_synthvid`). The kernel keeps only the firmware framebuffer mapping, the boot log and panic screen, and the `MkSurfacePresent` blit used when no driver is up (`src/syscall/dispatch/router/graphics_present/blit.rs:22-67`).
- **design.** Composition is all CPU. The compositor sends FLUSH with damage rectangles, and the driver copies them into its backing store, then does `TRANSFER_TO_HOST_2D` and `RESOURCE_FLUSH` ([`userland/capsule_driver_virtio_gpu/src/display/show.rs:37-58`](../../userland/capsule_driver_virtio_gpu/src/display/show.rs#L37-L58 "Gpu")).
- **design.** virtio-gpu offers `VIRGL`. The capsule runs one 3D probe, creates a context, clears and reads back, then tears down. It logs the result and draws nothing through 3D (`userland/capsule_driver_virtio_gpu/src/setup/probes.rs:53-55`). It polls and holds no interrupt.
- **design.** `intel_display` covers display only: takeover on Haswell to Raptor Lake, modeset on Gen9, GGTT, planes, cursor, DP and HDMI. It has no render or GT engine and no GuC or HuC, and it has never booted, since QEMU has no Intel graphics. AMD has a register-document survey and no code. NVIDIA is enumerate-only.
- **design.** DMA confinement is the strongest piece:
  - every claim attaches the IOMMU domain of the capsule itself before the device is powered, and IOVAs map only the grants of the capsule (`src/hardware/broker/claim/claim.rs:60-61`, `confine/capsule.rs:33-64`);
  - a device no IOMMU unit translates is refused, and on x86 a claim without interrupt remapping is refused, except on a Standard boot with no unit in service at all, which takes the no-IOMMU posture with the consent of the person from the boot menu (and stops without it): claims go ahead unconfined and the boot says so (`src/memory/iommu/no_iommu.rs`); Hardened and Air-Gapped stop instead;
  - a virtio device must offer `ACCESS_PLATFORM`.

  VT-d and AMD-Vi are both on in every image and block faulting sources. AMD-Vi has booted enforcing under the QEMU `amd-iommu` (`docs/hardware/evidence/2026-10-25/seeded-iommu/`), not yet on an AMD machine. A QEMU boot with no vIOMMU, not Hardened or Air-Gapped, drives virtio-gpu unconfined under the posture, with `device DMA not confined by hardware` on the splash (`docs/release-evidence/0.9.3/gpu-no-iommu-1/`).

### What a real GPU path needs

In order, each step inside a capsule, none in the kernel:

1. **UEFI GOP.** It works today as the fallback. It is unaccelerated, and on most real machines it is one fixed mode.
2. **virtio-gpu 3D under QEMU (`virtio-vga-gl`, virglrenderer on the host).** The pieces, in order:
   - Turn the 3D probe into a context per client capsule.
   - Give each context resources: `RESOURCE_CREATE_3D` and `ATTACH_BACKING`, backed by pages from the capsule IOMMU domain only.
   - Pass client command streams to `SUBMIT_3D` through a validated virgl command parser, which is fuzzed. The host is also hardened, but the capsule must not forward a stream it did not check.
   - Track fences by interrupt rather than by polling.
   - Let the compositor import a client render target as a scanout source.

   The command parser and the per-context resource table are the new untrusted-input surface. Each gets a proof crate, a mutant, and a fuzz target.
3. **Intel modeset in a capsule on real hardware.** `intel_display` booted on a Gen9 to Gen12 machine with VT-d enforcing. It must survive takeover from GOP without a black screen, and recover on hotplug.
4. **Intel command submission.** A separate capsule from display. Its pieces:
   - GuC firmware loading, with a signed blob that is versioned and measured;
   - per-context PPGTT, where the page tables of the GPU itself map only the grants of that client, layered under the IOMMU domain;
   - execlists or GuC submission;
   - a batch-buffer validator;
   - a reset and hang path that cannot reach outside the capsule.

   This is the larger task. Nothing exists for it.
5. **AMD.** Display through DCN needs the AMD documents question settled first. Command submission needs PSP and SMU firmware handling, the same shape as Intel.

The hard rule through all of it: the device DMA is confined by the IOMMU to the domain of the capsule itself. Where a machine has no IOMMU in front of the GPU, the capsule gets no DMA at all.
