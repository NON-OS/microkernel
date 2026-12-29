# agent: `agent "<goal>"` from the Terminal. The planner writes a sealed test
# for each task and shows it, the person types yes, then the coder writes each
# file in engine.tide, the tester runs its test in the Linux box and the
# reviewer reads what passed (src/lib.rs). Built on the std PAL so it reads
# its arguments and the yes of the person like any command-line tool, and
# registered by hand in the tool registry of the kernel (dev_tools.rs).
#
# A development program until the release signer signs it: no make lane
# signs or enrolls it, and an image of development carries it (make full,
# tools/nonos_config/full.py), signed by the development seal or own keys.

CAPSULE_BUILD_STD          := std,panic_abort
CAPSULE_SLUG               := agent
CAPSULE_HANDLE             := tool.agent
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/tool_agent
CAPSULE_BIN_NAME           := agent1
CAPSULE_FEATURE            := nonos-capsule-agent
CAPSULE_NAMESPACE          := systems.nonos.tool.agent
CAPSULE_SERVICE_ENDPOINT   := service:5018:tool.agent
CAPSULE_REPLY_ENDPOINT     := reply:5019:endpoint.tool.agent.reply
# CoreExec|IPC|Memory|FileSystem, each with the call that needs it in
# src/nonos.rs: IPC for engine.tide and the box, FileSystem for the files of
# the run and the logs the City reads. No Network, Crypto or DriveModels.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, installed only when the spawn grant names it, which the kernel
# serial_debug_cap() does on a `capsule-serial-debug` build: what the agent
# prints is then copied to the serial line, where a walk reads the run.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_DEV_ONLY           := 1
# ProcessSpawn (1 << 44), the right MkToolRun asks to start tool.linux.box
# (src/userspace/tool_capsules/linux_box.rs): a development seal alone adds it.
CAPSULE_DEV_OPTIONAL_CAPS  := 0x100000000000
CAPSULE_IPC_PEERS          := engine.tide vfs_pool
CAPSULE_LABEL              := Agent
CAPSULE_SUMMARY            := Plans, writes and tests Python for a goal.
CAPSULE_KIND               := ai
# It sends to engine.tide alone; the Terminal starts it and the kernel starts
# the box for it (MkToolRun), so those two are wanted, not sent to.
CAPSULE_NEEDS              := engine.tide
CAPSULE_WANTS              := app.terminal app.linux.box
include nonos-mk/capsule.mk
