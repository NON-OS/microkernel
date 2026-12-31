# NØNOS userland: capsule_linux
# eKisNonos <ekisanon@proton.me>
#
# The Linux personality. ForeignExec is the whole point of this capsule
# and no other capsule holds it: it is the right to create a process the
# kernel has not verified, build its address space, and answer the calls
# it makes. Crypto is there for getrandom, Debug for the guest console
# until the file layer carries it, and the rest is the ordinary capsule
# floor.
#
# LocalSign (0x200000000, optional, asked for by the install role alone) is
# what lets this capsule vouch for a package it installed.
# Without it MkLocalSign is refused, every package goes into the store
# with no trailer, and the exec gate then refuses all of them: the
# marketplace installs software that can never run. It is a narrow
# right. The trailer is made against the root of the machine, and that
# root verifies nothing until a human confirms a code on the console,
# which lapses at the next boot.
#
# = CoreExec 0x1 | IPC 0x8 | Memory 0x10 | Crypto 0x20 | FileSystem 0x40
#   | Debug 0x100 | GfxQuery 0x800 | GfxCreate 0x1000 | StoreWrite 0x4000000
#   | ForeignExec 0x100000000 = 0x104001979
# FileSystem and StoreWrite are those of the data volume: a guest reads a model
# under /models, and the personality imports a model it pins.
# GfxQuery and GfxCreate are what any windowed app holds, for a guest
# Wayland surface; it presents through the compositor, so no GfxPresent.

CAPSULE_SLUG             := linux
CAPSULE_HANDLE           := app.linux
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_linux
CAPSULE_BIN_NAME         := linux
CAPSULE_FEATURE          := nonos-capsule-linux
CAPSULE_NAMESPACE        := systems.nonos.app.linux
CAPSULE_SERVICE_ENDPOINT := service:4936:app.linux
CAPSULE_REPLY_ENDPOINT   := reply:4937:endpoint.app.linux.reply
# The install, run and terminal roles (src/userspace/capsule_linux/roles.rs)
# answer on their own endpoints. The spawn gate refuses any endpoint the signed
# manifest does not list, so without these every store install, every run of
# an installed package and every `linux` command in the terminal was refused
# before the capsule started. The two app.linux.term.N pairs are the slots a
# terminal runs a Qwen tier in, as its own child
# (src/userspace/capsule_linux/terminal/roles.rs); 4944/4945 belong to a Linux
# guest (Guests.mk), so they start at 4946. No role but install holds
# Network: the guests of a run reach the anonymity network on the grant their
# front makes (design/network-grant.md).
CAPSULE_INSTANCE_ENDPOINTS := service:4938:app.linux.install reply:4939:endpoint.app.linux.install.reply service:4942:app.linux.run reply:4943:endpoint.app.linux.run.reply service:5188:app.linux.keep reply:5189:endpoint.app.linux.keep.reply service:5100:app.linux.term reply:5101:endpoint.app.linux.term.reply service:4946:app.linux.term.1 reply:4947:endpoint.app.linux.term.1.reply service:4948:app.linux.term.2 reply:4949:endpoint.app.linux.term.2.reply
CAPSULE_REQUIRED_CAPS    := 0x104001979
# Network (bit 2), LocalSign (bit 33) and StreamImport (bit 34) are optional:
# the install role asks for all three, to reach a package mirror through
# net.sockets, to vouch for what it installed (roles.rs), and to start the
# model fetcher, which holds StreamImport, within its own capabilities; the
# run.net role asks for Network alone. No run holds LocalSign or
# StreamImport, so a guest that escapes into the personality cannot sign a
# policy for itself or feed the data volume. Keyring (bit 28) is the run
# role's alone: the key of a kept home is had from the keyring, which answers
# that role its two home operations and no other.
CAPSULE_OPTIONAL_CAPS    := 0x610000004
CAPSULE_CAPS_CEILING     := 0x71400197D
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_linux
# Development images only (tools/nix/capsules-dev.json): The mirror of Alpine is
# the relay of the host at 10.0.2.2:8080, dialled directly (docs/build/dev-mirror.md).
CAPSULE_DEV_CARGO_FEATURES := dev-mirror,direct-route
CAPSULE_IPC_PEERS        := app.* clipboard compositor crypto_pool desktop_shell input_router keyring net.anon net.dns net.sockets net.socks5 policy power tool.model-fetch user_files vfs_pool wm
CAPSULE_LABEL            := Linux programs
CAPSULE_SUMMARY          := Runs Linux programs, each in a box of its own.
CAPSULE_NEEDS            := compositor wm input_router
include nonos-mk/capsule.mk
