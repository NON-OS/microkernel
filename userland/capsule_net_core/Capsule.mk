# net_core: smoltcp-backed network core. Drives the bound NIC driver
# capsule (a Wi-Fi card first, then a wired one, whichever has link) via a
# phy::Device and serves the net.* services from one smoltcp Interface.
# Identity service `net.core`; real service names registered at runtime.

CAPSULE_SLUG             := net-core
CAPSULE_HANDLE           := net.core
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_core
CAPSULE_BIN_NAME         := net_core
CAPSULE_FEATURE          := nonos-capsule-net-core
CAPSULE_NAMESPACE        := systems.nonos.net.core
CAPSULE_SERVICE_ENDPOINT := service:4480:net.core
CAPSULE_REPLY_ENDPOINT   := reply:4481:endpoint.net.core.reply
# CoreExec|IPC|Memory|Crypto|Network|FileSystem|RegisterService
# FileSystem: autojoin reads the saved Wi-Fi networks through vfs
# (nonos_wifi_client::load), which serves only a holder of it.
CAPSULE_REQUIRED_CAPS    := 0x0047d
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_core
# Lets a connect off the Direct route still reach the dev-mirror of the host
# relay at 10.0.2.2:8080 (capsule_linux install/mirror.rs carries the
# matching feature; docs/build/dev-mirror.md), and the lab server of the
# recon probe at 10.0.2.2:18082 (net.sockets carries the matching feature),
# never set in a release build.
CAPSULE_DEV_CARGO_FEATURES := dev-mirror,devnet,direct-route,recon-lab-route
CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell driver.ax88179_0 driver.cdc_ecm0 driver.cdc_ncm0 driver.e1000_0 driver.e1000e_0 driver.igb_0 driver.igc_0 driver.iwlwifi0 driver.ixgbe_0 driver.mt7921e0 driver.netvsc0 driver.pcnet0 driver.rndis0 driver.rtl8139_0 driver.rtl8153_0 driver.rtl8169_0 driver.rtl8821ce0 driver.rtl8822ce0 driver.rtl8852be0 driver.tulip0 driver.virtio_net0 driver.virtio_net1 driver.vmxnet3_0 input_router net.anon net.dhcp.client net.dns net.ip net.ntp.client net.nym net.sockets net.tcp net.udp policy power vfs_pool wm
CAPSULE_LABEL            := Network
CAPSULE_SUMMARY          := The network: addresses, names and connections.
CAPSULE_WITHOUT          := nothing would reach the network
CAPSULE_NEEDS            := nic
CAPSULE_PROVIDES         := net.tcp net.udp net.dns net.ip net.dhcp.client
include nonos-mk/capsule.mk
