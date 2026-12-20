# Code map

The NONOS repository as a map: every top-level directory, every kernel module and every userland directory, each with its size and a link to the page that explains it. On 2026-12-20 the tree holds 77,924 tracked files and 7,048,200 lines in 46 top-level directories and the files at the root. The map says where code lives and how big it is; what the code does is on the pages it links.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    data["nonos-data public keys"]
    enroll["nonos-stark-enroll"]
    tools["tools and nonos-sign"]
    loader["nonos-bootloader"]
    measure["nonos-boot-measure"]
    kernel["src kernel"]
    caps["userland capsules"]
    libs["userland libraries"]
    proofs["userland proof crates"]
    verif["verification"]
    formal["formal Lean model"]
    refuse["spawn refused"]
    tools -->|"build and sign image"| loader
    data -->|"trust roots"| loader
    enroll -->|"trailers and roots"| loader
    loader -->|"verified handoff"| kernel
    measure -->|"linked: checks the loader"| kernel
    kernel -->|"v5 path folds to root"| caps
    kernel -->|"path does not fold"| refuse
    libs -->|"linked into"| caps
    proofs -->|"mount source by path"| caps
    proofs -->|"mount source by path"| kernel
    verif -->|"Kani, Verus, Lean"| kernel
    formal -->|"models the core"| kernel
    class kernel,measure ring0
    class caps,libs ring3
    class data,enroll,tools,loader trusted
    class refuse refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The whole, in one pass

- Boot: `nonos-bootloader` is the UEFI loader for the signed kernel image [`nonos-bootloader/README.md:3`](../../nonos-bootloader/README.md#L3 "UEFI"). It reads its trust roots from `nonos-data`, the public half of the trust chain [`nonos-data/README.md:3`](../../nonos-data/README.md#L3 "keystore"), and the trailers `nonos-stark-enroll` writes [`nonos-stark-enroll/README.md:3`](../../nonos-stark-enroll/README.md#L3 "trailers"). The kernel links `nonos-boot-measure` to check the loader that started it [`nonos-boot-measure/README.md:3`](../../nonos-boot-measure/README.md#L3 "bootloader").
- Kernel: `src/` declares its modules in the crate root [`src/lib.rs:80`](../../src/lib.rs#L80 "arch"); see [kernel](kernel.md).
- Capsules: a capsule is admitted by a v5 Poseidon path folded to the kernel root; no proof is checked per capsule, and any other trailer is refused [`src/security/capsule_attest/path.rs:17`](../../src/security/capsule_attest/path.rs#L17 "NZKPATH2"). See [userland](userland.md).
- Proofs: the `*_proofs` crates mount real kernel or capsule source by `#[path]` and test it on the host [`userland/README.md:60`](../../userland/README.md#L60 "_proofs"); `verification/` holds runnable proofs, Kani, Verus and Lean [`verification/README.md:35`](../../verification/README.md#L35 "Kani"); `formal/` is one Lean 4 state machine of the security-critical core [`formal/README.md:5`](../../formal/README.md#L5 "formal").
- Tools: `tools/` holds the host programs that build, seal, boot, measure and check [tools/README.md:3](../../tools/README.md#L3 "tools"); none runs on a NONOS machine.

## The pages

| Page | What it maps | Size |
|---|---|---|
| [Top-level directories](top.md) | All 46 directories, with README links | 77,924 files, 7,048,200 lines |
| [Kernel](kernel.md) | The 29 top-level entries of `src/` and their internals pages | 7,579 files, 413,538 lines |
| [Userland](userland.md) | The 13 families of the 665 `userland/` directories, and the small families in full | 50,397 files, 3,833,783 lines |
| [Capsules](capsules.md) | The 123 `capsule_*` apps and services and the 67 `capsule_driver_*` drivers | |
| [Libraries](libraries.md) | The 137 `nonos_*` libraries | |
| [Proof crates](proofs.md) | The 268 `*_proofs` crates | |

## Where to start reading

Eight entry points, in the order a machine runs them, for an engineer new to the tree:

1. [`nonos-bootloader/src/main.rs:27`](../../nonos-bootloader/src/main.rs#L27 "efi_main"): `efi_main`, where the firmware enters the loader.
2. [`nonos-boot-measure/src/gate/membership.rs:34`](../../nonos-boot-measure/src/gate/membership.rs#L34 "membership"): the check of a measurement against its signed root, refusing a trailer that fails the format, path or proof check.
3. [`src/nonos_main.rs:56`](../../src/nonos_main.rs#L56 "kernel_entry"): `kernel_entry`, the first kernel function the loader reaches, with the handoff pointer.
4. [`src/kernel_core/init/entry/microkernel_init.rs:33`](../../src/kernel_core/init/entry/microkernel_init.rs#L33 "microkernel_init"): the staged init pipeline, run once.
5. [`src/kernel_core/init/entry/microkernel_main.rs:27`](../../src/kernel_core/init/entry/microkernel_main.rs#L27 "microkernel_main"): refuses an unchecked loader, creates init and never returns.
6. [`src/security/capsule_attest/path.rs:48`](../../src/security/capsule_attest/path.rs#L48 "verify_against"): the spawn gate that folds a capsule path to the kernel root.
7. [`src/syscall/entry.rs:29`](../../src/syscall/entry.rs#L29 "handle_syscall"): every system call enters here and goes to its contract dispatch.
8. [`userland/capsule_hello/src/main.rs:29`](../../userland/capsule_hello/src/main.rs#L29 "_start"): the smallest app capsule, beside its `Capsule.mk` [`userland/capsule_hello/Capsule.mk:1`](../../userland/capsule_hello/Capsule.mk#L1 "CAPSULE_SLUG").

## Limits

- Sizes are a snapshot of 2026-12-20 and count newlines in every tracked file, vendored and binary files included; they are not lines of NONOS code.
- The map places code; it does not say what is gated. Release status is in [the 0.9.4 release](../release/README.md); 0.9.4 is not yet released.
- `userland/README.md` gives 191 `Capsule.mk` files and 268 proof crates ([`userland/README.md:14-16`](../../userland/README.md#L14-L16 "Capsule.mk")), as the tree holds on 2026-12-20.

## Check it yourself

```sh
git ls-files | wc -l
git ls-files -z | xargs -0 cat | wc -l
git ls-files | cut -d/ -f1 | sort -u
python3 tools/doc_cite/doc_cite.py docs/code-map/*.md
```
