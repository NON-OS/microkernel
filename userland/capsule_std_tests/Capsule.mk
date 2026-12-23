# std_tests: the upstream std integration tests (library/std/tests), merged into
# one libtest program and run on a booted NONOS. Built with panic=unwind, so
# libtest catches the panic of a test as on any unwinding platform. spawn_proof
# starts it from the store once its own checks are done and relays its output
# to serial, so a development boot ends with the pass of the libtest, fail and ignore
# counts.

CAPSULE_BUILD_STD          := std,panic_unwind,test

CAPSULE_SLUG               := std-tests
CAPSULE_HANDLE             := std_tests
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_std_tests
CAPSULE_BIN_NAME           := std_tests
CAPSULE_FEATURE            := nonos-capsule-std-tests
CAPSULE_NAMESPACE          := systems.nonos.std_tests
CAPSULE_SERVICE_ENDPOINT   := service:4532:std_tests
CAPSULE_REPLY_ENDPOINT     := reply:4533:endpoint.std_tests.reply
# The process tests start copies of this program, and those can start one
# more: three pairs past the first.
CAPSULE_INSTANCE_ENDPOINTS := service:4536:std_tests.1 reply:4537:endpoint.std_tests.1.reply \
                              service:4538:std_tests.2 reply:4539:endpoint.std_tests.2.reply \
                              service:4540:std_tests.3 reply:4541:endpoint.std_tests.3.reply
# CoreExec | IPC | Memory | FileSystem, and ProcessSpawn (1 << 44) for the
# process tests' children. All required: a child is started with exactly its
# the required set of manifest.
CAPSULE_REQUIRED_CAPS      := 0x100000000059
# Debug (0x100) is not needed for the results: the output of a test goes up its
# inherited stdout to those of spawn_proof, which reaches serial. Like every capsule
# but the Linux console, it holds Debug only as optional.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_TEST_HARNESS       := 1
CAPSULE_DEV_ONLY           := 1

CAPSULE_IPC_PEERS        := net.dns net.sockets vfs_pool
CAPSULE_SUMMARY          := Runs the tests of the Rust standard library.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
