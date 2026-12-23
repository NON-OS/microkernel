# kernel_core

`src/kernel_core/` runs the ordered bring-up after the handoff is accepted, refuses an unchecked loader or an install the image cannot do, creates `init` and enters userspace, and owns the one path by which a signed capsule image becomes a process. It guarantees that no userspace runs before the loader verdict is enforced, and that the capabilities installed on a capsule come from its verified manifest, bounded by the image ceiling, never from what the spawn site asked for ([`src/kernel_core/mod.rs:17`](../../src/kernel_core/mod.rs#L17 "kernel"), [`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:25`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L25 "requested_caps")).

`microkernel_init` and `microkernel_main` are called by `kernel_entry` after [boot](boot.md) builds the `KernelHandoff` ([`src/nonos_main.rs:122`](../../src/nonos_main.rs#L122 "microkernel_init")).

## From handoff to userspace

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    ent["init_boot_entropy"] -->|then| mem["arch memory, firmware, core services"]
    mem -->|then| vm["VM and protection, extended state"]
    vm -->|after paging| dma["init_dma_protection"]
    dma -->|then| post["crypto self-test"]
    post -->|then| base["platform baseline, framebuffer, CPU protection"]
    base -->|then| rt["device routing, process runtime"]
    rt -->|then| ap["start_secondary_cpus"]
    ap -->|microkernel_main| gate["install and loader refusals"]
    gate -->|refused| stop["boot::stop"]
    gate -->|admitted| init["create init, run_init"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class ent,mem,vm,dma,post,base,rt,ap,gate ring0
    class init ring3
    class stop refused
```

## The init order and why

`microkernel_init` is a fixed list; each stage file argues its own place ([`src/kernel_core/init/entry/microkernel_init.rs:33`](../../src/kernel_core/init/entry/microkernel_init.rs#L33 "microkernel_init")).

- Boot entropy first: the canary and allocator seeds read the boot nonce and keep a constant if it is not set yet.
- `init_core_services` brings up the speculation barriers first, then the RNG, the IPC MAC secret, the boot CPU SMP state, the scheduler and the clocks; any failure there ends in `fatal`, which logs the stage and calls `boot::stop` ([`src/kernel_core/init/entry/init_core_services.rs:48`](../../src/kernel_core/init/entry/init_core_services.rs#L48 "init_ipc_secret"), [`src/kernel_core/init/entry/fatal.rs:22`](../../src/kernel_core/init/entry/fatal.rs#L22 "fatal")).
- DMA protection runs right after paging, because reaching a remapping unit means mapping its register window, and before any driver capsule can ask for DMA ([`src/kernel_core/init/entry/microkernel_init.rs:60`](../../src/kernel_core/init/entry/microkernel_init.rs#L60 "init_dma_protection")).
- The crypto power-on self-test runs after the heap and before anything verifies a capsule signature. Its result is discarded here: a failed known-answer test is logged as `[CRYPTO-POST] FAIL` and the boot goes on ([`src/kernel_core/init/entry/microkernel_init.rs:66`](../../src/kernel_core/init/entry/microkernel_init.rs#L66 "run_selftest")).
- `init_platform_baseline` runs once (a second call returns): it remaps the PCI windows, assigns unassigned BARs, enumerates PCI, seeds the hardware broker, then draws entropy, the boot session nonce and the token signing key ([`src/kernel_core/init/platform/baseline.rs:39`](../../src/kernel_core/init/platform/baseline.rs#L39 "init_platform_baseline")). On x86_64 `init_core_systems` has already run it.
- The framebuffer is mapped only after the paging manager is up, then CPU protection is enforced, device routing and the process runtime come up, and the other CPUs start last ([`src/kernel_core/init/entry/microkernel_init.rs:106`](../../src/kernel_core/init/entry/microkernel_init.rs#L106 "start_secondary_cpus")).

`microkernel_main` refuses a boot-menu install on an image without the setup wizard and the install capsule, and enforces the bootloader verdict: a refused loader, or a boot with no boot-root record or loader trailer, starts no userspace ([`src/kernel_core/init/entry/install_refusal.rs:38`](../../src/kernel_core/init/entry/install_refusal.rs#L38 "refuse_install_without_installer"), [`src/kernel_core/init/entry/loader_refusal.rs:31`](../../src/kernel_core/init/entry/loader_refusal.rs#L31 "refuse_unchecked_loader")). It holds the log 2.5 s only when the log is on screen (NKA-2026-164), creates `init`, its address space and kernel stack, each failure a `boot::stop`, and runs `userspace::run_init` on the init stack rather than the boot stack of the CPU ([`src/kernel_core/init/entry/microkernel_main.rs:80`](../../src/kernel_core/init/entry/microkernel_main.rs#L80 "run_on_task_stack")).

## The spawn gate

`spawn_verified` and its variants funnel into `spawn_verified_start` ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:27`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L27 "spawn_verified")). Before install, `preflight::run` decodes and verifies the identity certificate under the trust anchor, measures the image once with BLAKE3, verifies the manifest against that measurement and the declared endpoints, then applies the image ceiling and the IPC peer list ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:30`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L30 "run")). The installed word is the verified one ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:69-75`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L69-L75 "install_caps")):

```rust
    let install_caps = verification.1;
    // The image ceiling binds every capsule: over it, no spawn.
    let ceiling = crate::security::image_ceiling::ceiling();
    if crate::security::image_ceiling::gate(install_caps, ceiling).is_err() {
        crate::security::image_ceiling::report(spec.name, install_caps);
        return Err(SpawnError::ImageCeiling);
    }
```

Every refusal is a `SpawnError`: a missing image, a rejected certificate, manifest or attestation, the image ceiling, a missing peer list outside a development kernel, a profile refusal, a kill during install, a stopped workbench ([`src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs:25`](../../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs#L25 "SpawnError")).

## The subtree

| Directory | Holds |
|---|---|
| `init/entry/` | `microkernel_init`, `microkernel_main`, one file per stage, the refusals, `fatal` |
| `init/platform/` | the baseline, entropy, the broker seed, the boot session nonce, the token signing key |
| `init/memory/`, `init/framebuffer/` | early memory and the low DMA span; the console framebuffer |
| `process_spawn/capsule_spawn/` | `runner/` (preflight, gates, install), `from_vfs/`, `admitted_copies/`, `spec.rs` |
| `process_spawn/` | kernel and user stacks, the initial context, deferred stack frees |
| `surface_registry/` | shared framebuffer surfaces and input rings; `dump_surface_accounting` ([`dump.rs:23`](../../src/kernel_core/surface_registry/dump.rs#L23 "dump_surface_accounting")) |
| `capsule_blobs/` | capsule blobs, only with `nonos-capsule-blobs` ([`mod.rs:22`](../../src/kernel_core/mod.rs#L22 "capsule_blobs")) |

## Limits

- A failed crypto self-test does not stop the boot.
- The on-screen boot log hold busy-waits up to 2.5 s.

## Check it yourself

```sh
grep -n '^    init_\|run_selftest\|start_secondary' src/kernel_core/init/entry/microkernel_init.rs
cargo test --manifest-path userland/kernel_proofs/Cargo.toml spawn_kill
```

See also: [Processes and capsule spawn](../kernel/processes-and-spawn.md), [boot](boot.md), [userspace](userspace.md), [process](process.md), [security](security.md).
