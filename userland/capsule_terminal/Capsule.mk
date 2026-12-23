CAPSULE_SLUG             := terminal
CAPSULE_HANDLE           := app.terminal
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_terminal
CAPSULE_BIN_NAME         := terminal
CAPSULE_FEATURE          := nonos-capsule-terminal
CAPSULE_NAMESPACE        := systems.nonos.app.terminal
CAPSULE_SERVICE_ENDPOINT := service:4722:app.terminal
CAPSULE_REPLY_ENDPOINT   := reply:4723:endpoint.app.terminal.reply
# Endpoints for up to three extra on-demand windows. Each pair is declared in
# the signed manifest so a runtime-spawned instance can register its own
# service and receive its own compositor window.
CAPSULE_INSTANCE_ENDPOINTS := \
	service:4740:app.terminal.1 reply:4741:endpoint.app.terminal.1.reply \
	service:4742:app.terminal.2 reply:4743:endpoint.app.terminal.2.reply \
	service:4744:app.terminal.3 reply:4745:endpoint.app.terminal.3.reply
# CoreExec|Network|IPC|Memory|Crypto|FileSystem|GraphicsDisplayQuery|GraphicsSurfaceCreate|
# SpawnWindow|AppInstall|AttestRead. AppInstall is the right to ask the system
# to install or uninstall a marketplace listing and to read where that stands,
# which `market install`, `market uninstall`, `market list` and `market info`
# do: the person at the prompt asks, as at the button of the Marketplace window.
# SpawnWindow makes the Terminal a launcher: what `nox install` loads and the
# tools it runs get the capabilities of their own manifest, not those of the Terminal.
CAPSULE_REQUIRED_CAPS    := 0xc100187d
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for its [APP] log lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
# LocalSign (1 << 33), ProcessSpawn (1 << 44) and Keyring (1 << 28), for a
# development image alone: `nonos dev build` tags, `nonos dev run` starts and
# `nonos dev publish` asks the keyring for the developer key. Only a development
# seal puts them in the manifest optional caps and the ceiling; a release
# terminal holds none (a signer capsule is the release shape).
CAPSULE_DEV_OPTIONAL_CAPS := 0x100210000000
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_terminal
# Files the build reads that are not Rust sources, so make rebuilds the
# Terminal when one changes: the version it shows, and the templates
# `nonos dev new` copies (userland/nonos_dev/src/template.rs, include_str!).
CAPSULE_EXTRA_DEPS       := VERSION $(shell find userland/nonos_dev/templates -type f 2>/dev/null | sort)

CAPSULE_IPC_PEERS        := app.* attest clipboard compositor crypto_pool desktop_shell input_router installer keyring market.index net.anon net.dhcp.client net.dns net.ip net.nym net.sockets net.socks5 net.tcp policy power std_proof tool.model-fetch tool.tokei vfs_pool wm
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := Terminal
CAPSULE_SUMMARY          := A Terminal with the NONOS shell and its tools.
CAPSULE_NEEDS            := compositor wm input_router
include nonos-mk/capsule.mk
