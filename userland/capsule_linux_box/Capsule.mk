# NØNOS userland: capsule_linux_box
#
# The Linux box: capsule_linux's tree built with the box-only rule
# (../capsule_linux/src/linux/box_only.rs), so it runs one program, in the
# box its caller names first, and nothing else. A caller holding
# ProcessSpawn starts it through MkToolRun as tool.linux.box
# (src/userspace/capsule_linux_box): the agent runner's tests run here.
#
# It holds the fewest rights a boxed run needs, and none a box may not use:
# = CoreExec 0x1 | IPC 0x8 | Memory 0x10 | Crypto 0x20 | FileSystem 0x40
#   | ForeignExec 0x100000000 = 0x100000079
# ForeignExec makes and answers the guest process; FileSystem reads the
# store's programs and keeps the run's private folders; Crypto is
# getrandom. No Network: a box's guests reach nothing off the machine. No
# StoreWrite, LocalSign or StreamImport: it installs and vouches for
# nothing. No GfxQuery or GfxCreate: a box shows no window. Debug (0x100)
# is optional, for the guest console, and this capsule is development-only.

CAPSULE_SLUG             := linux_box
CAPSULE_HANDLE           := app.linux.box
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_linux_box
CAPSULE_BIN_NAME         := linux-box
CAPSULE_FEATURE          := nonos-capsule-linux-box
CAPSULE_NAMESPACE        := systems.nonos.app.linux.box
# 4950/4951 are app.prove's and 4958/4959 the dyn test guest's: 5016/5017
# is the first pair no capsule, guest or served run holds.
CAPSULE_SERVICE_ENDPOINT := service:5016:app.linux.box
CAPSULE_REPLY_ENDPOINT   := reply:5017:endpoint.app.linux.box.reply
CAPSULE_REQUIRED_CAPS    := 0x100000079
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_CAPS_CEILING     := 0x100000179
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_linux_box
CAPSULE_DEV_ONLY         := 1
CAPSULE_KIND             := runtime
CAPSULE_LABEL            := Linux box
CAPSULE_SUMMARY          := Runs one Linux program in the box its caller names.
# The store, and nothing else: no network service, no person's files
# (user_files), no window, no clipboard, no power.
CAPSULE_IPC_PEERS        := vfs_pool
include nonos-mk/capsule.mk
