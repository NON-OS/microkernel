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

# The Go port bring-up proof: a native Go program (GOOS=nonos) built by
# the toolchain of the port from src/, spawned at boot in a development image.
CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := go-proof
CAPSULE_HANDLE             := go_proof
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_go_proof
CAPSULE_BIN_NAME           := go_proof
CAPSULE_FEATURE            := nonos-capsule-go-proof
CAPSULE_NAMESPACE          := systems.nonos.go_proof
CAPSULE_SERVICE_ENDPOINT   := service:4552:go_proof
CAPSULE_REPLY_ENDPOINT     := reply:4553:endpoint.go_proof.reply
# The os/exec check starts a second copy of the program as its child.
CAPSULE_INSTANCE_ENDPOINTS := service:4554:go_proof.1 reply:4555:endpoint.go_proof.1.reply
# CoreExec | Network | IPC | Memory | FileSystem, and ProcessSpawn (1 << 44)
# for the child. All required: a child is started with its manifest
# required set.
CAPSULE_REQUIRED_CAPS      := 0x10000000005D
CAPSULE_OPTIONAL_CAPS      := 0x100
# The machine the user target names, as mk/20-build.mk builds it: amd64
# into target/upstream-go-proof, any other GOARCH beside it.
GO_PROOF_GOARCH := $(patsubst x86_64,amd64,$(patsubst aarch64,arm64,$(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))))
CAPSULE_PREBUILT_BIN       := target/upstream-go-proof$(if $(filter amd64,$(GO_PROOF_GOARCH)),,-$(GO_PROOF_GOARCH))/bin/go_proof
CAPSULE_KERNEL_MIRROR      := src/userspace/capsule_go_proof

CAPSULE_IPC_PEERS        := net.dns net.sockets vfs_pool
CAPSULE_LABEL            := Go limits
CAPSULE_SUMMARY          := Shows that a Go program runs and keeps its limits.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
