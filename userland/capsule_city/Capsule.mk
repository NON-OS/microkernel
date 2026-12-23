CAPSULE_SLUG             := city
CAPSULE_HANDLE           := app.city
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_city
CAPSULE_BIN_NAME         := city
CAPSULE_NAMESPACE        := systems.nonos.app.city
CAPSULE_SERVICE_ENDPOINT := service:5230:app.city
CAPSULE_REPLY_ENDPOINT   := reply:5231:endpoint.app.city.reply
# CoreExec|Network|IPC|Memory|FileSystem|GraphicsDisplayQuery|
# GraphicsSurfaceCreate|AttestRead: Network for the line of the Agora to net.nym,
# which a send needs beside IPC; FileSystem for the flight recorder logs
# under /home/.city; AttestRead for the process table unredacted, the
# attestation registry and the kernel log tail the refusals of the city are
# read from.
CAPSULE_FEATURE          := nonos-capsule-city
CAPSULE_REQUIRED_CAPS    := 0x8000185D
# Debug, granted only by a build that compiles `capsule-serial-debug`.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_city
# A development capsule until the release signer enrols it: dev images only.
CAPSULE_DEV_ONLY         := 1
# The development image replays a 16-agent recorded log and says its frame
# time on the serial line (src/city/frametime.rs).
CAPSULE_DEV_CARGO_FEATURES := city-frametime,city-recorder,city-agora

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell input_router market.index net.dns net.nym net.sockets policy power vfs_pool wm
CAPSULE_LABEL            := City
CAPSULE_SUMMARY          := Draws the agents on this machine as a city.
CAPSULE_KIND             := ai
CAPSULE_NEEDS            := compositor wm input_router
include nonos-mk/capsule.mk
