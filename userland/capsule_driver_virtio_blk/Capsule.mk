# virtio_blk: virtio block device. PCI MMIO or PIO + MSI-X (INTx when
# the function has no MSI-X) + DMA. The capsule maps three DMA regions
# (queue ring, request header, data buffer) and never unmaps them
# itself: the device is reset and the release of the claim takes them.
# Block IO transits IPC; no FS policy lives in the driver.

CAPSULE_SLUG             := driver-virtio-blk
CAPSULE_HANDLE           := driver.virtio_blk0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_virtio_blk
CAPSULE_BIN_NAME         := driver_virtio_blk
CAPSULE_FEATURE          := nonos-capsule-driver-virtio-blk
CAPSULE_NAMESPACE        := systems.nonos.driver.virtio_blk0
CAPSULE_SERVICE_ENDPOINT := service:4202:driver.virtio_blk0
CAPSULE_REPLY_ENDPOINT   := reply:4203:endpoint.4294967304
# One instance per virtio-blk function: the kernel starts driver.virtio_blk1
# and up on the second function and after (virtio_blk_capsule/instances.rs),
# so a package drive beside the data disk has a driver of its own.
CAPSULE_INSTANCE_ENDPOINTS := service:4344:driver.virtio_blk1 reply:4345:endpoint.4294967544 service:4346:driver.virtio_blk2 reply:4347:endpoint.4294967545 service:4348:driver.virtio_blk3 reply:4349:endpoint.4294967546
# CoreExec|IPC|Memory|Driver|DeviceEnum|Mmio|Irq|Dma|Pio = 0x1F8019
CAPSULE_REQUIRED_CAPS    := 0x1F8019
# Debug, so the setup retry loop can say which step it is stuck on (a silent
# store driver reads as a vfs timeout two layers up); granted only by a build
# that compiles `capsule-serial-debug`: the kernel mirror folds it in through
# serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/virtio_blk_capsule

CAPSULE_IPC_PEERS        := net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := QEMU disks
CAPSULE_SUMMARY          := The disks of a QEMU or KVM virtual machine.
CAPSULE_PROVIDES         := disk
include nonos-mk/capsule.mk
