# nox_probe: a development image check that nox_settle reads the NOX set on
# the local chain of the --dev-chain lane. It asks one READ of each contract
# of the settle_proto view table; nox_settle answers only after the runtime
# matched its pin. It says each result on the serial line and exits.
# Development images only.
CAPSULE_SLUG             := nox-probe
CAPSULE_HANDLE           := nox_probe
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_nox_probe
CAPSULE_BIN_NAME         := nox_probe
CAPSULE_FEATURE          := nonos-capsule-nox-probe
CAPSULE_NAMESPACE        := systems.nonos.nox_probe
CAPSULE_SERVICE_ENDPOINT := service:5208:nox_probe
CAPSULE_REPLY_ENDPOINT   := reply:5209:endpoint.nox_probe.reply
# CoreExec | IPC | Memory = 0x01 | 0x08 | 0x10; Debug, for its serial lines,
# is optional.
CAPSULE_REQUIRED_CAPS    := 0x19
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_nox_probe
CAPSULE_DEV_ONLY         := 1
# The development capsule set alone knows the local test chain (P5).
CAPSULE_DEV_CARGO_FEATURES := devnet

CAPSULE_IPC_PEERS        := app.* installer market.index nox_settle payment power
CAPSULE_LABEL            := NOX contract probe
CAPSULE_SUMMARY          := Reads the NOX contracts once at boot, to test them.
CAPSULE_NEEDS            := nox_settle
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
