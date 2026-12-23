# virtio_gpu: virtio display controller. PCI MMIO + DMA, polled. Both the
# modern and the legacy layout are reached through a memory BAR
# (userland/nonos_virtio), so it holds no Pio: an I/O BAR is read off the
# device record (src/discover/bars.rs) and never claimed.
# The capsule owns device initialization and the control queue; UI,
# compositor policy, surfaces, and focus stay outside the driver.

CAPSULE_SLUG             := driver-virtio-gpu
CAPSULE_HANDLE           := driver.virtio_gpu0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_virtio_gpu
CAPSULE_BIN_NAME         := driver_virtio_gpu
CAPSULE_FEATURE          := nonos-capsule-driver-virtio-gpu
CAPSULE_NAMESPACE        := systems.nonos.driver.virtio_gpu0
CAPSULE_SERVICE_ENDPOINT := service:4226:driver.virtio_gpu0
CAPSULE_REPLY_ENDPOINT   := reply:4227:endpoint.4294967316
# IPC | Memory | GraphicsSurfaceCreate | DeviceEnum | Driver | Mmio | Dma
# = 0x08 | 0x10 | 0x1000 | 0x8000 | 0x10000 | 0x20000 | 0x80000 = 0xB9018
# No Irq: the driver polls its rings and makes no MkIrq* call (and posts
# no input), the only calls Irq admits. A driver moved to interrupts
# takes the bit back.
# Debug must stay in the manifest, as an optional bit, because the kernel
# grants it through serial_debug_cap() under the capsule-serial-debug build:
# a grant outside the manifest once made the spawn gate reject this driver,
# leaving the compositor with no gpu backend.
CAPSULE_REQUIRED_CAPS    := 0xB9018
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/virtio_gpu_capsule

CAPSULE_IPC_PEERS        := compositor net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := QEMU screen
CAPSULE_SUMMARY          := The screen of a QEMU or KVM virtual machine.
CAPSULE_PROVIDES         := display
include nonos-mk/capsule.mk
