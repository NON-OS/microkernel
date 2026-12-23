CAPSULE_SLUG             := settings
CAPSULE_HANDLE           := app.settings
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_settings
CAPSULE_BIN_NAME         := settings
CAPSULE_FEATURE          := nonos-capsule-settings
CAPSULE_NAMESPACE        := systems.nonos.app.settings
CAPSULE_SERVICE_ENDPOINT := service:4728:app.settings
CAPSULE_REPLY_ENDPOINT   := reply:4729:endpoint.app.settings.reply
CAPSULE_INSTANCE_ENDPOINTS := service:4834:app.settings.1 reply:4835:endpoint.app.settings.1.reply service:4836:app.settings.2 reply:4837:endpoint.app.settings.2.reply
# CoreExec|Network|IPC|Memory|Crypto|FileSystem|GraphicsDisplayQuery|GraphicsSurfaceCreate|
# DeviceEnum
# Network is required to call net.dhcp.client for the Wi-Fi lease status.
# Crypto derives the TPM key that seals and opens saved Wi-Fi networks.
# FileSystem: those networks are read and kept through vfs
# (nonos_wifi_client::saved), which serves only a holder of it.
CAPSULE_REQUIRED_CAPS    := 0x987d
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for its [APP] log lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_settings

CAPSULE_IPC_PEERS        := app.* audio.server clipboard compositor desktop_shell driver.bt_usb0 driver.iwlwifi0 driver.mt7921e0 driver.netvsc0 driver.rtl8821ce0 driver.rtl8822ce0 driver.rtl8852be0 input_router net.dhcp.client net.dns net.ip net.nym net.sockets policy power vfs_pool wm
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := Settings
CAPSULE_SUMMARY          := Screen, sound, network and privacy settings.
CAPSULE_NEEDS            := compositor wm input_router
include nonos-mk/capsule.mk
