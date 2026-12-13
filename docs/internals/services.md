# services

`src/services/` is the kernel-side plumbing for system services, and only that: the capability bits a service needs, the named-endpoint registry that kernel-side IPC clients look services up in, and the liveness/restart lifecycle primitives. The service *implementations* are userland capsules: no protocol or engine logic lives here (`src/services/mod.rs` says so in its header).

The registry is where the "reaching a network service costs the Network bit" rule lives: eleven named services carry traffic off the machine, and the registry ORs the Network bit onto the capabilities any caller needs to reach them.

## Registry, caps and lifecycle

```mermaid
flowchart TB
    reg["register_endpoint<br/>registry.rs:42"] --> ep[("named endpoints")]
    lookup["lookup_service / lookup_port<br/>registry.rs:66 / :70"] --> ep
    policy["NETWORK_SERVICES (11)<br/>registry/policy.rs:26"] --> req["required_caps (OR Network)<br/>registry/policy.rs:40"]
    reach["caller_may_reach<br/>registry/peers_check.rs:54"] --> ep
    sup["Supervised::tick<br/>lifecycle/supervisor.rs:29"] --> resp["should_respawn<br/>lifecycle/state/respawn.rs:32"]
    resp --> alive["is_alive (pid + generation)<br/>lifecycle/state/liveness.rs:40"]
    alive --> ptable["process table"]
```

A service registers a named (or ported) endpoint tied to its pid. Kernel-side clients look it up by name or port, and reachability is checked against a peer policy: with the network-services list forcing the Network bit. The lifecycle side tracks whether a capsule is still alive (by pid and generation) and decides, per the restart policy, whether to respawn it.

## The subtree

```
src/services/
  mod.rs            re-exports caps + registry
  registry.rs       register_endpoint, lookup_service, lookup_port
  registry/         policy (NETWORK_SERVICES, required_caps), endpoint, peers_check, held
  caps/             ServiceCap, check_service_cap, CapError
  lifecycle/        supervisor (Supervised, tick), registry (liveness), transport, reply_wait
    state/          CapsuleState, liveness, respawn, constants
```

## Key items

| Item | Where | What it does |
|---|---|---|
| `register_endpoint` | [`src/services/registry.rs:68`](../../src/services/registry.rs#L68 "register_endpoint") | Add a named/ported endpoint for a pid. |
| `lookup_service` / `lookup_port` | [`src/services/registry.rs:86`](../../src/services/registry.rs#L86 "lookup_service") / `:70` | Find an endpoint by name or port. |
| `NETWORK_SERVICES` | [`src/services/registry/policy.rs:26`](../../src/services/registry/policy.rs#L26 "NETWORK_SERVICES") | The 11 services that need the Network bit (`net.core`..`net.socks5`). |
| `required_caps` | [`src/services/registry/policy.rs:88`](../../src/services/registry/policy.rs#L88 "required_caps") | OR the Network bit onto a network service caps. |
| `struct ServiceEndpoint` | [`src/services/registry/endpoint.rs:22`](../../src/services/registry/endpoint.rs#L22 "ServiceEndpoint") | A name/port/pid/caps record. |
| `caller_may_reach` | [`src/services/registry/peers_check.rs:58`](../../src/services/registry/peers_check.rs#L58 "caller_may_reach") | The reachability policy check. |
| `check_service_cap` | [`src/services/caps/check.rs:25`](../../src/services/caps/check.rs#L25 "check_service_cap") | Verify a caller holds a service caps. |
| `struct Supervised` | [`src/services/lifecycle/supervisor.rs:23`](../../src/services/lifecycle/supervisor.rs#L23 "Supervised") | A supervised capsule: name + state fn + spawn fn. |
| `Supervised::tick` | [`src/services/lifecycle/supervisor.rs:29`](../../src/services/lifecycle/supervisor.rs#L29 "tick") | Respawn dead capsules per the restart policy. |
| `should_respawn` | [`src/services/lifecycle/state/respawn.rs:32`](../../src/services/lifecycle/state/respawn.rs#L32 "should_respawn") | The restart gate. On the extracted code it never panics and says yes exactly when the restart count is below the limit and the capsule never exited or the debounce time has passed since its last exit (`should_respawn_spec`, `verification/extraction/lean/NonosExtraction/RespawnDecideRefinement.lean`). |
| `is_alive` | [`src/services/lifecycle/state/liveness.rs:40`](../../src/services/lifecycle/state/liveness.rs#L40 "is_alive") | Whether a capsule pid+generation is still live. |

## Wiring

- **Calls into:** [capabilities](capabilities.md) (the caps and the policy pull from `crate::capabilities`), and the [process](process.md) table (the lifecycle checks `is_alive`).
- **Called by:** [userspace](userspace.md) (the capsule kernel-mirrors register endpoints and `CapsuleState`; the supervisor of init drives the restarts) and the [ipc](ipc.md)/[syscall](syscall.md) clients doing endpoint lookups.

## See also

- [IPC services](../userland/ipc-services.md): the services themselves, with their endpoints.
- [userspace](userspace.md): init, which starts and supervises them.
- [capabilities](capabilities.md): the Network bit the registry enforces.
- [ipc](ipc.md): the message layer endpoints are reached over.
