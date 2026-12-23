# desktop_shell capsule. Owns desktop policy, shell surfaces, tray
# dispatch, and app-launch IPC. It consumes compositor/wm services
# and never talks to graphics hardware directly.

CAPSULE_SLUG             := desktop-shell
CAPSULE_HANDLE           := desktop_shell
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_desktop_shell
CAPSULE_BIN_NAME         := desktop_shell
CAPSULE_FEATURE          := nonos-capsule-desktop-shell
CAPSULE_NAMESPACE        := systems.nonos.desktop_shell
CAPSULE_SERVICE_ENDPOINT := service:4410:desktop_shell
CAPSULE_REPLY_ENDPOINT   := reply:4411:endpoint.desktop_shell.reply
# CoreExec | Network | IPC | Memory | FileSystem | GraphicsSurfaceCreate | SpawnWindow
# | Keyring
# = 0x01 | 0x04 | 0x08 | 0x10 | 0x40 | 0x1000 | 0x1000000 | 0x10000000 = 0x1100105d
# FileSystem: the desktop lists the root and asks the state of the store through
# vfs (src/vfs_client), which serves only a holder of it.
# No GraphicsDisplayQuery: the shell learns the screen size from the
# compositor and makes neither call that bit admits.
# Keyring: the passphrase of the lock screen is checked, set and its sealed
# record loaded through the keyring (src/keyring_client), whose endpoint
# admits only a holder of it.
# Debug, which is optional, carries the shell-frametime counter and the
# stuck-setup line in src/wait_for_setup.rs. Must stay in sync with requested_caps in
# src/userspace/capsule_desktop_shell/spawn.rs.
CAPSULE_REQUIRED_CAPS    := 0x1100105D
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
# Uncomment for a frame-time measurement build; leave off for release.
# CAPSULE_CARGO_FEATURES := shell-frametime
# The dock of app icons and the Launchpad (Cargo feature desktop-dock) are off:
# the shell draws only the menu bar, registers no window with the window
# manager and keeps no band at the foot of the screen, so windows place and
# size against the whole height. Name desktop-dock here (comma-separated with
# any other feature) to build the shell with both. Every image takes the
# features named here; a development image can take it alone through
# CAPSULE_DEV_CARGO_FEATURES.
# CAPSULE_CARGO_FEATURES := desktop-dock
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_desktop_shell

CAPSULE_IPC_PEERS        := app.* audio.server clipboard compositor input_router installer keyring market.index net.dhcp.client net.dns net.sockets policy power power.off tool.* vfs_pool wallpaper wm
CAPSULE_LABEL            := Desktop
CAPSULE_SUMMARY          := Menu bar, icons, notices, lock screen, Power Off.
CAPSULE_NEEDS            := compositor wm input_router power.off
CAPSULE_WANTS            := wallpaper
include nonos-mk/capsule.mk
