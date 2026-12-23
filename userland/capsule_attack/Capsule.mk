# attack capsule. Test only, for the attack suite: a capsule that tries what
# an attacker would, and prints one [ATTACK] line per attempt with the
# the answer of kernel. Development images only: the selftest profile turns its
# kernel feature on, tools/nix/config.nix refuses it beside a release loader,
# and src/userspace/capsule_attack refuses it beside nonos-release. It holds
# the least a capsule runs on, so every attempt below is one it has no right
# to:
#
#   0x001  CoreExec  run at all
#   0x008  IPC       reach a service, which is where it tries to reach one
#                    that takes Network
#   0x010  Memory    MkMmap, which is where it asks for a fixed kernel address,
#                    and MkMprotect, asked for what it refuses
#   0x100  Debug     MkDebug, its only way to say what happened
#
# No Network, no Mmio, no Hardware, no Admin, no RegisterService.

CAPSULE_SLUG               := attack
CAPSULE_HANDLE             := test.attack
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_attack
CAPSULE_BIN_NAME           := attack
CAPSULE_FEATURE            := nonos-capsule-attack
CAPSULE_NAMESPACE          := systems.nonos.test.attack
CAPSULE_SERVICE_ENDPOINT   := service:4954:test.attack
CAPSULE_REPLY_ENDPOINT     := reply:4955:endpoint.test.attack.reply
# CoreExec|IPC|Memory|Debug
CAPSULE_REQUIRED_CAPS      := 0x119
CAPSULE_KERNEL_MIRROR      := src/userspace/capsule_attack
CAPSULE_BUILD_STD          := core
# A development test: never signed or enrolled by a make lane, enrolled by
# the seal for development images only.
CAPSULE_DEV_ONLY           := 1

CAPSULE_IPC_PEERS        := app.* clipboard desktop_shell driver.ahci0 driver.ax88179_0 driver.bga0 driver.bootfb0 driver.cdc_ecm0 driver.cdc_ncm0 driver.e1000_0 driver.e1000e_0 driver.hda0 driver.hv_synthvid0 driver.i2c_hid0 driver.i2c_pci0 driver.igb_0 driver.igc_0 driver.intel_display0 driver.iwlwifi0 driver.ixgbe_0 driver.mt7921e0 driver.netvsc0 driver.nvme0 driver.pcnet0 driver.ps2_kbd0 driver.rndis0 driver.rtl8139_0 driver.rtl8153_0 driver.rtl8169_0 driver.rtl8821ce0 driver.rtl8822ce0 driver.rtl8852be0 driver.sdhci0 driver.tulip0 driver.ufs0 driver.usb_hid0 driver.usb_msc0 driver.virtio_blk0 driver.virtio_gpu0 driver.virtio_net0 driver.virtio_net1 driver.virtio_rng driver.vmware_svga0 driver.vmxnet3_0 driver.xhci0 installer market.index net.anon net.dns net.nym net.raw net.sockets net.socks5 net.tcp nox_settle power vfs_pool
CAPSULE_LABEL            := Attack attempts
CAPSULE_SUMMARY          := Tries at boot what an attacker would try.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
