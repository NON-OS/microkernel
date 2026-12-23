CAPSULE_SLUG             := audio_player
CAPSULE_HANDLE           := app.audio_player
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_audio_player
CAPSULE_BIN_NAME         := audio_player
CAPSULE_FEATURE          := nonos-capsule-audio-player
CAPSULE_NAMESPACE        := systems.nonos.app.audio_player
CAPSULE_SERVICE_ENDPOINT := service:4870:app.audio_player
CAPSULE_REPLY_ENDPOINT   := reply:4871:endpoint.app.audio_player.reply
CAPSULE_INSTANCE_ENDPOINTS := service:4874:app.audio_player.1 reply:4875:endpoint.app.audio_player.1.reply service:4876:app.audio_player.2 reply:4877:endpoint.app.audio_player.2.reply
# CoreExec|Network|IPC|Memory|Crypto|FileSystem|GraphicsDisplayQuery|GraphicsSurfaceCreate
# Network and Crypto: Music downloads an MP3 over the chosen route, Tor by
# default, through TLS.
CAPSULE_REQUIRED_CAPS    := 0x187d
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_audio_player

CAPSULE_IPC_PEERS        := app.* audio.server clipboard compositor crypto_pool desktop_shell input_router net.anon net.dns net.sockets net.socks5 policy power vfs_pool wm
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := Music
CAPSULE_SUMMARY          := Plays music files.
CAPSULE_NEEDS            := compositor wm input_router audio.server
include nonos-mk/capsule.mk
