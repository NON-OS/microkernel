# Userspace

`src/userspace/` is the kernel half of the running system: `run_init`, which starts every capsule in a fixed order and then becomes the supervisor loop, and one kernel-side mirror per capsule (its embedded signed bytes, its spawn function, its `CapsuleState`). The capsule programs live under `userland/`. The guarantees: init never returns, and a core service that ends is started again under its restart policy until the policy is spent, then reported once ([`src/userspace/init/supervisor/watch_rule.rs:87-99`](../../src/userspace/init/supervisor/watch_rule.rs#L87-L99 "GiveUp")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    main["microkernel_main"]:::ring0
    runinit["run_init"]:::ring0
    plan["spawn plan<br/>ramfs to apps"]:::ring0
    boot["capsule_boot::boot"]:::ring0
    cap["capsule"]:::ring3
    life["lifecycle::register"]:::ring0
    watch["supervisor::watch"]:::ring0
    iloop["init_loop, 1 s tick"]:::ring0
    rule["watch_rule::next"]:::ring0
    give["GiveUp: logged once"]:::refused
    main -->|create init pid| runinit
    runinit -->|fixed order| plan
    plan -->|one capsule| boot
    boot -->|spawn_fn| cap
    boot -->|on success| life
    boot -->|core service| watch
    runinit -->|after every stage| iloop
    iloop -->|watch::tick| rule
    rule -->|Restart: capsule_boot::restart| cap
    rule -->|restarts spent| give
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The init order

`microkernel_main` creates the init process and calls `run_init` ([`src/kernel_core/init/entry/microkernel_main.rs:88`](../../src/kernel_core/init/entry/microkernel_main.rs#L88 "run_init")). `run_init` applies the profile, runs the proof and test capsules its features turn on, then the nine stages in order: ramfs, the core services, the display core, the drivers, the VFS, the network, the desktop, the market and the apps. Shield, the recon and tokio probes, the attack suite on its feature, the spawn report and the final payload follow, and `init_loop` takes over ([`src/userspace/init/entry.rs:21-54`](../../src/userspace/init/entry.rs#L21-L54 "init_loop")). A stage the build or profile left out is an empty function, for example `spawn_market` without its feature ([`src/userspace/init/spawn_plan/core.rs:46`](../../src/userspace/init/spawn_plan/core.rs#L46 "spawn_market")).

`capsule_boot::boot` spawns one capsule. On success it registers the `CapsuleState` with the lifecycle and hands the capsule to the watch; on failure it notes the error, and a capsule the build or profile left out is logged as information, not as an error ([`src/userspace/init/capsule_boot/run.rs:25-51`](../../src/userspace/init/capsule_boot/run.rs#L25-L51 "boot")).

## The supervisor

`init_loop` ticks once every 1,000 ms: it polls the lifecycle registry, runs the watch, spawns late capsules and steps the boot census. Between ticks it serves window-instance spawns, installs and prove jobs, raising its own priority from `Low` to `Normal` only while such work is queued ([`src/userspace/init/supervisor/loop_impl.rs:25-62`](../../src/userspace/init/supervisor/loop_impl.rs#L25-L62 "init_loop")).

Only names in `WATCHED` are restarted: 32 services, from `ramfs` and `vfs` through the network stack to `shield` and `acpi`. Drivers, apps, setup, the installer and the Linux personality are left out on purpose, as each ends by design ([`src/userspace/init/supervisor/watch_rule.rs:17-28`](../../src/userspace/init/supervisor/watch_rule.rs#L17-L28 "WATCHED")). One driver is watched apart from the list, that of the built-in keyboard of an Apple Mac, which never ends on purpose: at most 3 restarts in a row, then its census row says K36 (`watch_driver`, [`src/userspace/init/supervisor/watch.rs:65`](../../src/userspace/init/supervisor/watch.rs#L65 "watch_driver")). The decision is a pure function:

[`src/userspace/init/supervisor/watch_rule.rs:87-99`](../../src/userspace/init/supervisor/watch_rule.rs#L87-L99 "next")
```rust
pub(crate) fn next(alive: bool, started: bool, due: bool, spent: bool, dead_for: u64) -> Next {
    if alive || !started {
        return Next::Leave;
    }
    if spent {
        return Next::GiveUp;
    }
    if due && dead_for >= SETTLE_MS {
        Next::Restart
    } else {
        Next::Leave
    }
}
```

`due` is `CapsuleState::should_respawn` (8 restarts, 2,000 ms debounce by default, see [services](services.md#lifecycle)), and `SETTLE_MS` is 1,000 ms ([`src/userspace/init/supervisor/watch_rule.rs:74`](../../src/userspace/init/supervisor/watch_rule.rs#L74 "SETTLE_MS")). `watch::tick` clones the `WATCHED` list and drops its lock before it restarts anything, so a spawn never runs under it ([`src/userspace/init/supervisor/watch.rs:58-60`](../../src/userspace/init/supervisor/watch.rs#L58-L60 "clone")).

## Interfaces

| Item | Where | What it does |
|---|---|---|
| `run_init` | [`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init") | The fixed-order bring-up, then the loop; re-exported at [`src/userspace/mod.rs:86`](../../src/userspace/mod.rs#L86 "run_init"). |
| `spawn_ramfs` ... `spawn_market` | [`src/userspace/init/spawn_plan/orchestrator.rs:17`](../../src/userspace/init/spawn_plan/orchestrator.rs#L17 "spawn_ramfs") | The stages; `spawn_apps` is in `app_orchestrator.rs`. |
| `watch` / `tick` | [`src/userspace/init/supervisor/watch.rs:46`](../../src/userspace/init/supervisor/watch.rs#L46 "watch") / [`:103`](../../src/userspace/init/supervisor/watch.rs#L103 "tick") | Watch a core service; restart or give up. |
| `restart` | [`src/userspace/init/capsule_boot/run.rs:71`](../../src/userspace/init/capsule_boot/run.rs#L71 "restart") | Spawn a watched service again. |
| `request` | [`src/userspace/init/instance_spawn/request.rs:39`](../../src/userspace/init/instance_spawn/request.rs#L39 "request") | Queue a runtime app spawn for init to serve. |

The tree holds 78 `capsule_<name>/` mirrors, most with `mod.rs`, `embed.rs`, `spawn.rs` and `state.rs` (for example `src/userspace/capsule_net_core/`), `tool_capsules/` for the command-line tools, and `init/` (counted on 2026-12-14).

## Limits

- A watched service that has used its restarts stays down until reboot ([`src/userspace/init/supervisor/watch.rs:90-98`](../../src/userspace/init/supervisor/watch.rs#L90-L98 "until reboot")).
- O-K1 and O-K2 (boot to the City in under 2 minutes, then under 15 seconds) are open ([OS rows](../release/0.9.4/os.md)).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml supervisor_tests
cargo test --manifest-path userland/kernel_proofs/Cargo.toml spawn_bounds
```

See also [Processes and capsule spawn](../kernel/processes-and-spawn.md), [The capsule model](../userland/README.md), [services](services.md) and [kernel_core](kernel-core.md).
