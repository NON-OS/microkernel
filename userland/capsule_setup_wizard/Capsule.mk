# setup_wizard capsule. First-boot setup wizard: attaches a fullscreen
# compositor surface, grabs the keyboard, walks the user through setup
# (keyboard, name, time zone, mode, network, wallpaper, Qwen model), then
# exits so the kernel brings up the desktop. Same leaf-renderer capset as
# input_probe (no SurfaceMap/Present), plus EnrolDevRoot: setup is where a
# person lets this machine run what it installs, and no app window holds
# that right. Plus Crypto: the TPM-derived key that seals a Wi-Fi network
# setup remembers. Plus FileSystem: what setup keeps, the consent and the
# remembered network, goes through vfs, which serves only a holder of it.

CAPSULE_SLUG             := setup-wizard
CAPSULE_HANDLE           := app.setup_wizard
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_setup_wizard
CAPSULE_BIN_NAME         := setup_wizard
CAPSULE_FEATURE          := nonos-capsule-setup-wizard
CAPSULE_NAMESPACE        := systems.nonos.app.setup_wizard
CAPSULE_SERVICE_ENDPOINT := service:4794:app.setup_wizard
CAPSULE_REPLY_ENDPOINT   := reply:4795:endpoint.app.setup_wizard.reply
# Keyring (0x10000000): the first passphrase of the lock screen goes to the
# keyring (OP_LOCK_SET), whose endpoint admits only a holder of it.
CAPSULE_REQUIRED_CAPS    := 0x18001879
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_setup_wizard
# build.rs reads the Qwen pins, so a changed pin rebuilds setup.
CAPSULE_EXTRA_DEPS       := $(CAPSULE_DIR)/build.rs \
                            $(shell find userland/capsule_install/brand -type f -not -name "*.py" 2>/dev/null | sort) \
                            $(wildcard userland/capsule_linux/src/linux/file/models/pinned*.rs)

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell driver.ax88179_0 driver.cdc_ecm0 driver.cdc_ncm0 driver.e1000_0 driver.e1000e_0 driver.i2c_hid0 driver.i2c_hid1 driver.igb_0 driver.igc_0 driver.iwlwifi0 driver.ixgbe_0 driver.mt7921e0 driver.netvsc0 driver.pcnet0 driver.ps2_kbd0 driver.rndis0 driver.rtl8139_0 driver.rtl8153_0 driver.rtl8169_0 driver.rtl8821ce0 driver.rtl8822ce0 driver.rtl8852be0 driver.tulip0 driver.usb_hid0 driver.virtio_net0 driver.virtio_net1 driver.vmxnet3_0 input_router keyring net.dns net.sockets policy power vfs_pool wm
# Direct, offered as a route: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := First setup
CAPSULE_SUMMARY          := Asks keyboard, name, passphrase and network once.
CAPSULE_NEEDS            := compositor input_router keyring
include nonos-mk/capsule.mk
