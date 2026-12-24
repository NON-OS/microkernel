# capsule_tokio_smoke

Runtime gate for the NONOS tokio stack: tokio, mio and a socket2 shim, each patched to a copy
under `userland/vendor` ([config.toml](../upstream-src/tokio-smoke/.cargo/config.toml#L1-L4 "patch")).
It builds a current-thread tokio runtime
([`main.rs:62`](../upstream-src/tokio-smoke/src/main.rs#L62 "new_current_thread")), opens a TCP
connection to the host and port in its arguments or the built-in default, sends an HTTP/1.0 GET
and prints the first line of the answer
([`main.rs:28-56`](../upstream-src/tokio-smoke/src/main.rs#L28-L56 "once")). It tries 30 times,
one second apart, and prints `[TOKIO-SMOKE]` lines
([`main.rs:71-81`](../upstream-src/tokio-smoke/src/main.rs#L71-L81 "attempt")).

Then it runs a UDP echo bench: 1, 4 and 8 sockets, 400 rounds, 3 repeats, then 10 seconds with
eight idle sockets, printing `[TOKIO-BENCH]` lines
([`bench.rs:16-22`](../upstream-src/tokio-smoke/src/bench.rs#L16-L22 "BENCH_SOCKETS"),
[`bench.rs:24`](../upstream-src/tokio-smoke/src/bench.rs#L24 "all"),
[`main.rs:83`](../upstream-src/tokio-smoke/src/main.rs#L83 "bench")). A run with no echo
service ends the bench early
([`bench_run.rs:34`](../upstream-src/tokio-smoke/src/bench_run.rs#L34 "println")).

- The binary is built by its own rule in `mk/20-build.mk` from
  `userland/upstream-src/tokio-smoke` with `cargo install --path . --locked`
  ([`mk/20-build.mk:500-511`](../../mk/20-build.mk#L500-L511 "UPSTREAM_TOKIO_SMOKE_SRC")) and taken
  as `CAPSULE_PREBUILT_BIN := target/upstream-tokio-smoke/tokio-smoke`
  ([Capsule.mk](Capsule.mk#L30 "CAPSULE_PREBUILT_BIN")).
- `CAPSULE_REQUIRED_CAPS = 0x1d`: CoreExec, Network, IPC and Memory
  ([Capsule.mk](Capsule.mk#L24 "CAPSULE_REQUIRED_CAPS"),
  [`spawn.rs:51-54`](../../src/userspace/capsule_tokio_smoke/spawn.rs#L51-L54 "CoreExec")). Debug
  (`0x100`) is optional and only a `capsule-serial-debug` build grants it
  ([`spawn.rs:55`](../../src/userspace/capsule_tokio_smoke/spawn.rs#L55 "serial_debug_cap")); the
  ceiling is `0x11d` ([Capsule.mk](Capsule.mk#L29 "CAPSULE_CAPS_CEILING")).
- Service `service:4504:tokio_smoke`, reply `reply:4505:endpoint.tokio_smoke.reply`
  ([Capsule.mk](Capsule.mk#L22-L23 "CAPSULE_SERVICE_ENDPOINT")).
- Init spawns it at boot under the kernel feature `nonos-capsule-tokio-smoke`
  ([`entry.rs:151-153`](../../src/userspace/init/entry.rs#L151-L153 "run_tokio_smoke")). Only
  `microkernel-desktop-gui-async-gate`, the desktop plus this test, turns that feature on
  ([`Cargo.toml:1547-1550`](../../Cargo.toml#L1547-L1550 "microkernel")); the desktop tool set
  leaves it out ([`mk/20-build.mk:1595`](../../mk/20-build.mk#L1595 "tokio")).
- The terminal treats `tokio-smoke` as a store tool name
  ([`classify_tool.rs:31`](../capsule_terminal/src/jobs/classify_tool.rs#L31 "STORE_TOOLS")), but
  the store disk (`NONOS_STORE_DEMO_ENTRIES` in `mk/40-boot-disk.mk`,
  [`mk/40-boot-disk.mk:86`](../../mk/40-boot-disk.mk#L86 "NONOS_STORE_DEMO_ENTRIES")) does not carry it.

The std layer is described in
[docs/userland/libc.md](../../docs/userland/libc.md).
