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

# The test runner of the Go standard library: a native Go program (GOOS=nonos)
# built by the toolchain of the port from src/, spawned at boot in a development
# image. It runs each test binary the store of the image carries for it
# (/capsules/go_tests/<name>.elf), each signed under this capsule identity
# by the seal (tools/nonos_seal/go_tests.py), as its own child.
CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := go-tests
CAPSULE_HANDLE             := go_tests
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_go_tests
CAPSULE_BIN_NAME           := go_tests
CAPSULE_FEATURE            := nonos-capsule-go-tests
CAPSULE_NAMESPACE          := systems.nonos.go_tests
CAPSULE_SERVICE_ENDPOINT   := service:4544:go_tests
CAPSULE_REPLY_ENDPOINT     := reply:4545:endpoint.go_tests.reply
# A test binary runs in an instance pair of its own; a test that starts its
# own binary again (os/exec tests do) takes another.
CAPSULE_INSTANCE_ENDPOINTS := service:4546:go_tests.1 reply:4547:endpoint.go_tests.1.reply \
                              service:4548:go_tests.2 reply:4549:endpoint.go_tests.2.reply \
                              service:4550:go_tests.3 reply:4551:endpoint.go_tests.3.reply
# CoreExec | Network | IPC | Memory | FileSystem, and ProcessSpawn (1 << 44)
# for the test binaries. All required: a child is started with its
# manifest required set, and the manifest of every test binary asks for these.
CAPSULE_REQUIRED_CAPS      := 0x10000000005D
CAPSULE_OPTIONAL_CAPS      := 0x100
# The machine the user target names, as mk/20-build.mk builds it: amd64
# into target/upstream-go-tests, any other GOARCH beside it.
GO_TESTS_GOARCH := $(patsubst x86_64,amd64,$(patsubst aarch64,arm64,$(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))))
CAPSULE_PREBUILT_BIN       := target/upstream-go-tests$(if $(filter amd64,$(GO_TESTS_GOARCH)),,-$(GO_TESTS_GOARCH))/bin/go_tests
CAPSULE_KERNEL_MIRROR      := src/userspace/capsule_go_tests

CAPSULE_IPC_PEERS        := net.dns net.sockets vfs_pool
CAPSULE_LABEL            := Go port tests
CAPSULE_SUMMARY          := Runs the tests of the Go port.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
