# Toolkit service

The `toolkit` [capsule](../../overview/glossary-boot-root-record.md#capsule): a small service, no longer started at boot, which answers a health check and keeps one animation clock. It draws nothing and carries no theme. Apps draw with the toolkit library linked into each of them, not with this service.

## Library and service

`userland/toolkit/` builds both. The library, `nonos_toolkit`, is everything on the other design-system pages: themes, roles, sizes, widgets, icons and the paint layer, compiled into every app. The service is the same crate run as its own process. Its code is `server/` and `protocol/`, and the static checks keep the library free of kernel imports and IPC calls outside them (`nonos-ci/run-static-checks.sh:2767-2776`).

## Endpoints

| | Value | Where |
|---|---|---|
| Service | `service:4610:toolkit` | [`userland/toolkit/Capsule.mk:8-12`](../../../userland/toolkit/Capsule.mk#L8-L12 "service:4610:toolkit") |
| Reply | `reply:4611:endpoint.toolkit.reply` | [`userland/toolkit/Capsule.mk:8-12`](../../../userland/toolkit/Capsule.mk#L8-L12 "service:4610:toolkit") |
| Capabilities | `0x19`: CoreExec, IPC and Memory | `userland/toolkit/Capsule.mk:8-12` |
| Kernel mirror | `spawn_toolkit_capsule`, ports 4610 and 4611 | [`src/userspace/capsule_toolkit/spawn.rs:39-60`](../../../src/userspace/capsule_toolkit/spawn.rs#L39-L60 "spawn_toolkit_capsule") |

The kernel no longer starts it. The desktop start-up plan ends at the login screen ([`src/userspace/init/spawn_plan/desktop_services.rs:21-29`](../../../src/userspace/init/spawn_plan/desktop_services.rs#L21-L29 "spawn")), because nothing sends the service a request. A build with the `nonos-capsule-toolkit` feature still embeds the capsule and its spawner.

## Operations

The server loop takes each request with `mk_ipc_recv_from` on its endpoint and answers with `dispatch` (`userland/toolkit/src/server/runner.rs:36`; [`userland/toolkit/src/server/dispatch.rs:20-26`](../../../userland/toolkit/src/server/dispatch.rs#L20-L26 "dispatch")).

| Op | Name | Request | Reply |
|---|---|---|---|
| `0x0000` | `TOOLKIT_OP_HEALTHCHECK` | empty | `STATUS_OK`, no body |
| `0x0002` | `TOOLKIT_OP_ANIMATION_TICK` | an optional little-endian `u64` delta | `STATUS_OK` and the new tick, 8 bytes little-endian |
| any other | | | `E_BAD_OP`, no body |

The ops are [`userland/toolkit/src/protocol/ops.rs:23-24`](../../../userland/toolkit/src/protocol/ops.rs#L23-L24 "TOOLKIT_OP_HEALTHCHECK"), the status codes `STATUS_OK` 0 and `E_BAD_OP` 1 ([`userland/toolkit/src/protocol/errno.rs:18-19`](../../../userland/toolkit/src/protocol/errno.rs#L18-L19 "E_BAD_OP")). A missing delta counts as 0, and a delta of 0 still moves the clock by one ([`userland/toolkit/src/animation/tick.rs:17-32`](../../../userland/toolkit/src/animation/tick.rs#L17-L32 "STATUS_OK"); [`userland/toolkit/src/animation/store/advance.rs:20-26`](../../../userland/toolkit/src/animation/store/advance.rs#L20-L26 "advance")). A reply buffer under 8 bytes gets no body.

## Retired operations

| Op | Name | What it did |
|---|---|---|
| `0x0001` | `TOOLKIT_OP_THEME_APPLY` | stored a theme in the service |
| `0x0003` | `TOOLKIT_OP_COMPONENT_RENDER` | drew a button or label for the caller |
| `0x0004` | `TOOLKIT_OP_THEME_GET` | gave the stored theme to an app each frame |

Each app now does that work for itself: the theme follows the policy store in every app ([Themes](themes.md)), and every app draws its own widgets. A later commit removed them, with the service component code and the client of the app skeleton for it. A request naming one is refused with `E_BAD_OP`, the same as an op never assigned, and the numbers are never reused ([`userland/toolkit/src/protocol/errno.rs:18-21`](../../../userland/toolkit/src/protocol/errno.rs#L18-L21 "E_BAD_OP")).

## Who waits for it

No app does. The app skeleton waits at start only for the compositor, the window manager and the input router ([`userland/app_skeleton/src/discover/require.rs:24-44`](../../../userland/app_skeleton/src/discover/require.rs#L24-L44 "require_peers"), `require_peers`). It used to wait for the toolkit too, so a toolkit service that came up late, or not at all, kept every app from opening; removed the wait.

## What proves it

- `a_retired_op_is_refused_as_unknown` sends 0x0001, 0x0003, 0x0004, the next number after them and `u16::MAX`, and checks each gets `(E_BAD_OP, 0)` with the reply buffer untouched, then that the health check still answers ([`userland/theme_proofs/src/toolkit_refusal_tests.rs:129-136`](../../../userland/theme_proofs/src/toolkit_refusal_tests.rs#L129-L136 "a_retired_op_is_refused_as_unknown")).
- `an_app_waits_for_the_compositor_wm_and_input_router_only` holds the skeleton to its three peers ([`userland/desktop_proofs/tests/skeleton_peers.rs:26-27`](../../../userland/desktop_proofs/tests/skeleton_peers.rs#L26-L27 "an_app_waits_for_the_compositor_wm_and_input_router_only")).
- The static checks fail if either op stops being routed, if a retired op name appears anywhere under `userland/`, if `component_dispatch` or the toolkit client of the skeleton comes back, or if the skeleton looks the toolkit up at start ([`nonos-ci/run-static-checks.sh:3054-3144`](../../../nonos-ci/run-static-checks.sh#L3054-L3144 "component_dispatch")).

## What it does not do

- Draw, or hold the theme. Both happen inside each app.
- Push anything. It only answers.
- Run, unless something starts it. No app, service or kernel path does.
