# net_l2: ethernet + ARP capsule. Talks to a NIC driver capsule
# over IPC (no hardware authority of its own) and serves the
# `net.l2` endpoint to upstream IP-stack capsules. No socket
# policy, no IP, no transport.

CAPSULE_SLUG             := net-l2
CAPSULE_HANDLE           := net.l2
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_l2
CAPSULE_BIN_NAME         := net_l2
CAPSULE_FEATURE          := nonos-capsule-net-l2
CAPSULE_NAMESPACE        := systems.nonos.net.l2
CAPSULE_SERVICE_ENDPOINT := service:4400:net.l2
CAPSULE_REPLY_ENDPOINT   := reply:4401:endpoint.net.l2.reply
# IPC|Memory|Network: no hardware caps; the NIC capsule owns those.
CAPSULE_REQUIRED_CAPS    := 0x0001c
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_l2

CAPSULE_IPC_PEERS        := app.settings app.settings.1 app.settings.2 driver.ax88179_0 driver.cdc_ecm0 driver.cdc_ncm0 driver.e1000_0 driver.e1000e_0 driver.igb_0 driver.igc_0 driver.iwlwifi0 driver.ixgbe_0 driver.mt7921e0 driver.netvsc0 driver.pcnet0 driver.rndis0 driver.rtl8139_0 driver.rtl8153_0 driver.rtl8169_0 driver.rtl8821ce0 driver.rtl8822ce0 driver.rtl8852be0 driver.tulip0 driver.virtio_net0 driver.virtio_net1 driver.vmxnet3_0 net.dhcp.client net.dns net.ip net.sockets power vfs_pool
CAPSULE_LABEL            := Card access alone
CAPSULE_SUMMARY          := Talks to the network card (only without net-core).
CAPSULE_NEEDS            := nic
CAPSULE_IDLE_BESIDE      := net-core
include nonos-mk/capsule.mk
