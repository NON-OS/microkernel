# Services

`src/services/` is the kernel side of system services: the endpoint registry that names them, the capability rules for reaching them, and the lifecycle state that tells a client whether the capsule it asked is still the one that answers. The implementations are userland capsules. The guarantees: one name and one port per endpoint, a network service is reached only with the `Network` bit, and a reply that crosses a respawn is refused `Stale` ([`src/services/lifecycle/transport/round_trip.rs:80-81`](../../src/services/lifecycle/transport/round_trip.rs#L80-L81 "Stale")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    spawn["capsule install"]:::ring0
    sysreg["MkIpc register"]:::ring0
    reg["register_endpoint<br/>ENDPOINTS, 256 max"]:::ring0
    policy["required_caps<br/>Network, Keyring, Crypto"]:::ring0
    send["send by name"]:::ring3
    reach["caller_may_reach"]:::ring0
    deny["IPC-DENY"]:::refused
    state["CapsuleState<br/>pid, generation"]:::ring0
    rt["round_trip"]:::ring0
    spawn -->|service port| reg
    sysreg -->|caps from| policy
    policy -->|endpoint caps| reg
    send -->|target name| reach
    reach -->|held to, signed list| deny
    reach -->|lookup_service| reg
    rt -->|generation at send| state
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The registry

`ENDPOINTS` is one `spin::Mutex<Vec<ServiceEndpoint>>`, at most `MAX_SERVICES` (256) entries ([`src/services/registry.rs:70-71`](../../src/services/registry.rs#L70-L71 "ENDPOINTS")). Registration refuses an owner that does not hold the caps the name needs, refuses a name or a port already taken by another, and accepts the same triple again as a no-op:

[`src/services/registry.rs:68-79`](../../src/services/registry.rs#L68-L79 "register_endpoint")
```rust
pub fn register_endpoint(name: &str, port: u32, pid: u32, caps: u64) -> Result<(), RegError> {
    if !auth::owner_has_required(pid, owner_caps(name, caps)) {
        return Err(RegError::PermissionDenied);
    }
    let mut eps = ENDPOINTS.lock();
    if eps.iter().any(|e| e.name == name && e.port == port && e.pid == pid) {
        return Ok(());
    }
    if eps.iter().any(|e| e.name == name || e.port == port) {
        return Err(RegError::Exists);
    }
    if eps.len() >= MAX_SERVICES {
```

Callers: the spawn install path registers the service port of a capsule, and `MkIpc` register goes through `required_caps` ([`src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs:123`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L123 "register_endpoint"), [`src/syscall/microkernel/ipc/register.rs:61`](../../src/syscall/microkernel/ipc/register.rs#L61 "required_caps")). Finalize drops every endpoint of an exited pid ([`src/process/exit/finalize.rs:101`](../../src/process/exit/finalize.rs#L101 "unregister_endpoints_for_pid")).

## Who may reach a service

`required_caps` adds `Network` to the 11 names in `NETWORK_SERVICES` (`net.core` to `net.socks5`, `net.dhcp.client` among them), `Keyring` to `keyring` and `Crypto` to `crypto_pool` ([`src/services/registry/policy.rs:88-99`](../../src/services/registry/policy.rs#L88-L99 "required_caps")). `owner_caps` drops `Crypto` from what the owner of `crypto_pool` must hold, since that bit only says who may ask ([`src/services/registry/policy.rs:108-113`](../../src/services/registry/policy.rs#L108-L113 "owner_caps")). A `ForeignExec` holder without `Network` reaches only the two anonymity fronts, `net.anon` and `net.socks5` ([`src/services/registry/policy.rs:72-86`](../../src/services/registry/policy.rs#L72-L86 "admits_foreign")).

`caller_may_reach` refuses a target held from the caller, one the signed peer list does not admit, and one the workbench gate refuses, then applies the held-to rule and logs `[IPC-DENY]` on refusal ([`src/services/registry/peers_check.rs:58-81`](../../src/services/registry/peers_check.rs#L58-L81 "caller_may_reach")).

## Lifecycle

`CapsuleState` holds the pid, a generation bumped on every `set_alive`, the restart count and the restart policy, all atomics ([`src/services/lifecycle/state/types.rs:21-28`](../../src/services/lifecycle/state/types.rs#L21-L28 "CapsuleState")). `is_alive` reads the process state with interrupts off, since a tick landing while init holds the state lock would spin on it, and clears the pid once the process has ended ([`src/services/lifecycle/state/liveness.rs:40-71`](../../src/services/lifecycle/state/liveness.rs#L40-L71 "is_alive")). `round_trip` takes the generation before it sends and refuses any reply seen under another, and drops whatever waited in the reply inbox before the request ([`src/services/lifecycle/transport/round_trip.rs:35-43`](../../src/services/lifecycle/transport/round_trip.rs#L35-L43 "gen_at_send")).

`should_respawn` says yes while the restart count is below the limit and either the capsule never exited or the debounce has passed since its last exit; the defaults are 8 restarts and 2,000 ms ([`src/services/lifecycle/state/respawn.rs:32-38`](../../src/services/lifecycle/state/respawn.rs#L32-L38 "should_respawn"), [`src/services/lifecycle/state/constants.rs:20-21`](../../src/services/lifecycle/state/constants.rs#L20-L21 "DEFAULT_MAX_RESTARTS")). The decision is proved in Lean on the extracted code (`should_respawn_spec`, `verification/extraction/lean/NonosExtraction/RespawnDecideRefinement.lean`).

## Interfaces

| Item | Where | What it does |
|---|---|---|
| `lookup_service` / `lookup_port` | [`src/services/registry.rs:91`](../../src/services/registry.rs#L91 "lookup_service") / [`src/services/registry.rs:95`](../../src/services/registry.rs#L95 "lookup_port") | Find an endpoint by name or port; a clone, the lock dropped. |
| `struct ServiceEndpoint` | [`src/services/registry/endpoint.rs:22`](../../src/services/registry/endpoint.rs#L22 "ServiceEndpoint") | Name, port, pid, required caps, and `held_to`. |
| `has_capability` | [`src/services/caps/check.rs:22`](../../src/services/caps/check.rs#L22 "has_capability") | Whether a pid holds the capability bits a driver capsule asks for. |
| `lifecycle::register` / `tick` | [`src/services/lifecycle/registry.rs:41`](../../src/services/lifecycle/registry.rs#L41 "register") / [`:50`](../../src/services/lifecycle/registry.rs#L50 "tick") | Name a `CapsuleState`; poll liveness, called once a second from init ([`src/userspace/init/supervisor/loop_impl.rs:35`](../../src/userspace/init/supervisor/loop_impl.rs#L35 "tick")). |
| `supervisor::tick` / `Supervised` | [`src/services/lifecycle/supervisor.rs:29`](../../src/services/lifecycle/supervisor.rs#L29 "tick") | A respawn loop over a list; re-exported as `supervisor_tick` with no caller in `src/`. Restarts are driven by the init watch ([userspace](userspace.md)). |

## Limits

- The registry is one global lock and a linear scan; it holds 256 endpoints ([`src/services/registry.rs:69`](../../src/services/registry.rs#L69 "MAX_SERVICES")).
- O-K4 (an IPC round trip published against a verified microkernel and Linux pipes) is open ([OS rows](../release/0.9.4/os.md)).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml service_policy
cargo test --manifest-path userland/kernel_proofs/Cargo.toml supervisor_tests
```

See also [IPC services](../userland/ipc-services.md), [ipc](ipc.md) and [capabilities](capabilities.md).
