# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
# recon_probe: a scope-checked HTTP probe for authorised testing, built from
# source against the std platform layer. It verifies the scope file SSH
# signature against /etc/nonos-recon/allowed_signers, refuses every target
# outside the scope, never follows a redirect, and appends each run to a
# hash-chained audit log. Source and tests: this directory.

CAPSULE_BUILD_STD          := std,panic_abort

CAPSULE_SLUG               := recon-probe
CAPSULE_HANDLE             := recon_probe
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_recon_probe
CAPSULE_BIN_NAME           := recon_probe
CAPSULE_FEATURE            := nonos-capsule-recon-probe
CAPSULE_NAMESPACE          := systems.nonos.tool.recon_probe
CAPSULE_SERVICE_ENDPOINT   := service:5210:tool.recon-probe
CAPSULE_REPLY_ENDPOINT     := reply:5211:endpoint.tool.recon-probe.reply
# CoreExec | Network | IPC | Memory | FileSystem = 0x01 | 0x04 | 0x08 | 0x10
# | 0x40 = 0x5D. Network for the probe sockets through net.sockets,
# FileSystem for the scope, its signature, the trust root and the audit log
# through vfs. Debug (0x100) optional: the lab run of only a test image asks for
# it, to copy the report to the serial log; from the terminal the report goes
# to the terminal. The terminal runs it as `recon-probe` through the kernel
# tool registry (src/userspace/tool_capsules/first_party.rs).
CAPSULE_REQUIRED_CAPS      := 0x5D
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_KERNEL_MIRROR      := src/userspace/capsule_recon_probe
# A development image prints each stage of a run on stderr.
CAPSULE_DEV_CARGO_FEATURES := traccia

CAPSULE_IPC_PEERS        := net.dns net.sockets vfs_pool
CAPSULE_LABEL            := Network scan probe
CAPSULE_SUMMARY          := Checks a network scan against a lab server.
CAPSULE_NEEDS            := net.sockets
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
