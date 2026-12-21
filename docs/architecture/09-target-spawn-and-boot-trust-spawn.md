# Spawn and boot trust: spawn today and in the target

How a capsule is spawned today, how the target spawns it, and the digest the kernel computes over what it loads.

## Today

Every capsule, boot-time or store-loaded, goes through one ring-0 path.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
  participant I as init (ring 0)
  participant G as spawn gate (ring 0)
  participant L as ELF loader (ring 0)
  I->>G: spawn_verified(spec)
  G->>G: profile gate
  G->>G: certificate, manifest, BLAKE3 of the ELF
  G->>G: image ceiling
  G->>G: attestation (v5 path to the root)
  G->>L: load_elf_entry_into(elf, asid)
  L->>L: map, relocate, RELRO
  G->>G: install caps, stacks, endpoints, record
```

1. `spawn_verified` refuses an image built without the capsule and applies the boot profile ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:28-32`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L28-L32 "spawn_verified")).
2. `preflight::run` verifies the identity certificate against the baked trust anchor ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:29-32`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L29-L32 "spawn_verified")), measures the ELF once with BLAKE3 ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:29`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L29 "spawn_verified")), verifies the manifest and its publisher signature against that measurement, the target triple, the requested capabilities and the declared endpoints ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:29-40`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L29-L40 "spawn_verified")), applies the image ceiling ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:29-33`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L29-L33 "spawn_verified")), and checks the attestation trailer against the measurement and the manifest required capabilities, under the vendor root first and then enrolled roots ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:29-34`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L29-L34 "spawn_verified"), [`src/security/capsule_attest/verify.rs:39-85`](../../src/security/capsule_attest/verify.rs#L39-L85 "verify_measured")).
3. `install` creates the process, loads the ELF with the kernel loader ([`src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs:110`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L110 "load_elf_into_pid")), installs the capabilities trimmed by the boot profile (`src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs:24-41`), maps stacks and the clock page, registers endpoints, records the measurement in the attestation registry and queues the process ([`src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs:94-138`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L94-L138 "add_to_run_queue")).

The binding between what was measured and what runs is implicit: the same kernel function holds the bytes it hashed and the bytes it copies into frames. A store-loaded capsule takes the same path through `MkCapsuleLoad`, whose handler calls `load_capsule_from_vfs` ([`src/syscall/microkernel/capsule_load/handle.rs:75`](../../src/syscall/microkernel/capsule_load/handle.rs#L75 "load_capsule_from_vfs")), which ends in `spawn_verified_as` ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs:73`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs#L73 "spawn_verified_as")).

## Target

Four userland roles and two kernel checks.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
  participant P as init or installer
  participant V as verifier
  participant LD as loader
  participant K as kernel
  P->>K: mem_seal(image)
  P->>V: verify(image, cert, manifest, trailer, requested)
  V->>V: certificate, manifest, attestation over D_file
  V->>V: compute D_load from the same bytes
  V->>K: verdict_create(D_file, D_load, class_set, ...)
  K-->>V: verdict handle
  V-->>P: verdict
  P->>K: as_create
  P->>LD: load(image, as)
  LD->>K: as_map, as_protect
  P->>K: process_create(as, quota, verdict)
  P->>K: process_start(p, entry, sp)
  K->>K: measure the mapped image span, compare with D_load
  K->>K: record D_load and D_file, start
```

### The two checks of the kernel

1. **The verdict check at `process_create`.** The kernel accepts a verdict only if it is a `Verdict` object, which only a holder of the `VerdictAuthority` capability can create, and that capability is granted only to a process whose recorded measurement equals the verifier digest pinned in the kernel image. The class mask of the new process is `verdict.class_set ∩ class_mask(creator) ∩ CEILING`. A verdict is single-use.
2. **The measurement check at `process_start`.** The kernel hashes the image span of the unstarted address space in a canonical order and compares it with `verdict.d_load`. On a mismatch the start is refused and the process is destroyed. On a match the kernel records `d_load`, `d_file`, the class mask, the authority of the verdict (vendor, enrolled or local) and the measurement of the creator in the measurement table, then starts the thread.

Nothing else in the spawn path is in ring 0.

### The canonical load digest

`D_load` is defined so that both the build and the kernel can compute it, and so that address-space randomisation does not change it:

```
page_digest(p) = BLAKE3(content(p))                    (4096 bytes)
D_load = BLAKE3(
    "nonos.load.v1" ||
    u64le(entry - base) || u64le(span_pages) ||
    for each page p in [base, base + span_pages * 4096), ascending:
        u64le(p - base) || u8(perms(p)) || page_digest(p)   (an unmapped page contributes perms 0 and 32 zero bytes)
)
```

The kernel enforces these rules at `process_start`:

- No page outside `[base, base + span)` is mapped executable.
- The entry point is inside the span, on an executable page.
- Pages outside the span (stack, heap, the clock page) are not measured; they cannot hold code that runs first, because nothing outside the span is executable.

Base independence comes from the self-relocating start ([migration/elf-loading.md](migration/elf-loading.md)): the pages hold the bytes of the file as linked, unrelocated, and the measured start code of the capsule applies its relocations after it runs. The digest is therefore a property of the image file alone, and the build can compute it next to the current `D_file`.
