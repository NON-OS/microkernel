# spawn_proof: std::process on NONOS through MkProcSpawn. Started at boot
# holding ProcessSpawn, it runs itself as a child with std Command and checks
# argv, cwd, environment, piped stdin to end of input, piped stdout and the exit
# code, then the refusals: a child past the caps of its parent, a tampered image,
# every endpoint pair live, and a child without ProcessSpawn at both spawn
# calls. One PASS/FAIL serial line each.

CAPSULE_BUILD_STD          := std,panic_abort

CAPSULE_SLUG               := spawn-proof
CAPSULE_HANDLE             := spawn_proof
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_spawn_proof
CAPSULE_BIN_NAME           := spawn_proof
CAPSULE_FEATURE            := nonos-capsule-spawn-proof
CAPSULE_NAMESPACE          := systems.nonos.spawn_proof
CAPSULE_SERVICE_ENDPOINT   := service:4506:spawn_proof
CAPSULE_REPLY_ENDPOINT     := reply:4507:endpoint.spawn_proof.reply
# Two more pairs, so a child, and a grandchild through it, run beside their
# parent; a fourth copy is busy.
CAPSULE_INSTANCE_ENDPOINTS := service:4514:spawn_proof.1 reply:4515:endpoint.spawn_proof.1.reply \
                              service:4542:spawn_proof.2 reply:4543:endpoint.spawn_proof.2.reply
# CoreExec | IPC | Memory | FileSystem = 0x59: the parent reads the child
# four files from the store.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug (0x100) for the serial lines, ProcessSpawn (1 << 44) for the parent,
# Network (0x4) for the socket checks, and Crypto (0x20), which the boot spawn
# never grants: the parent asks it for a child to show a request past its own
# caps is refused. EnrolDevRoot (1 << 27) and LocalSign (1 << 33): the parent
# gives the consent of this boot to run what the machine built, then starts a copy
# of itself with no certificate, as cargo starts a build script. Dev only.
CAPSULE_OPTIONAL_CAPS      := 0x100208000124
CAPSULE_KERNEL_MIRROR      := src/userspace/capsule_spawn_proof
# A development test: only a development seal enrolls it, and its files reach
# the store only of a development image whose kernel starts it
# (NONOS_STORE_SPAWN_PROOF_ENTRIES in mk/41-store-launcher.mk).
CAPSULE_DEV_ONLY           := 1

# installer: the ADR 0004 stage checks (src/stage_suite.rs) load stage_pad
# through it, the one route that stages in the first release. It serves a
# load by name to any sender; its package ops ask SpawnWindow or AppInstall,
# which this capsule never holds.
CAPSULE_IPC_PEERS        := installer net.dns net.sockets std_tests tool.cc-test tool.install vfs_pool wasm_spec
CAPSULE_LABEL            := Program start proof
CAPSULE_SUMMARY          := Checks how programs start other programs.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
