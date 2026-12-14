# 5. Processes, spawn and roots

Every ring 3 program is a process with its own address space. A signed
capsule runs only after the spawn gate finds its measurement in a tree whose
root the kernel trusts: the vendor root built into the kernel, or a root the
person enrolled on this machine. Section 5.2 names the starts that take
another proof, or none, and the capability word each one gets.

## 5.1 The spawn gate

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    s["signed start<br/>ELF, certificate, manifest, trailer"]:::ring3
    m["preflight<br/>certificate, manifest signature, caps within the manifest and the parent, image ceiling"]:::ring0
    g["verify_capsule_digest<br/>BLAKE3 of the ELF, required caps, epoch"]:::ring0
    v["vendor root<br/>built into the kernel"]:::trusted
    e["enrolled roots<br/>release roots are not tried"]:::trusted
    i["install_caps<br/>the word, then run"]:::ring0
    x["refused<br/>no process"]:::refused
    s --> m
    m -->|"a check fails"| x
    m -->|"all pass"| g
    g -->|"first"| v
    v -->|"path folds to the root"| i
    v -->|"no"| e
    e -->|"one admits it"| i
    e -->|"none"| x
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

The figure is the signed start: the image, `MkCapsuleLoad`, `MkToolRun` and
the signed form of `MkProcSpawn`. The gate builds the leaf itself from the
ELF it is about to run, the required capabilities of its manifest and the
policy epoch, folds the siblings the trailer carries, and compares the
result with the root of the kernel, never with a root the trailer names
([`src/security/capsule_attest/path.rs:17`](../src/security/capsule_attest/path.rs#L17 "spawn gate")).
It tries the vendor root first, then each enrolled root, and records which
one admitted the capsule
([`src/security/capsule_attest/verify.rs:44`](../src/security/capsule_attest/verify.rs#L44 "verify_capsule_digest")).
The vendor root is 32 bytes kept whole in `.rodata`
([`policy_root.rs:27`](../src/security/capsule_attest/policy_root.rs#L27 "ROOT")).
The table holds at most 16 roots
([`release_rule.rs:29`](../src/security/dev_roots/release_rule.rs#L29 "MAX_ROOTS")),
at most 12 of them release roots. A root is enrolled after a kernel code is
typed back ([section 4.3](04-capabilities-and-consent.md#43-consent)), or by
setup with `EnrolDevRoot`. The local root comes back on later boots from a
setup token, and release roots from a sealed list.

## 5.2 Where a process comes from

| Source | What it shows | Word it gets |
|---|---|---|
| the image, at boot | ELF, certificate, manifest, trailer | required plus granted optional; no caller bound |
| `MkCapsuleLoad`, by a holder of `SpawnBroker` or `ProcessSpawn` | the same; a bit the manifest does not declare is refused ([`asked.rs:31`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/asked.rs#L31 "within_manifest")) | required plus granted optional, inside the parent it is started for, unless that parent holds `SpawnWindow` ([`bound.rs:57`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L57 "check")) |
| `MkToolRun` | the same, from the image | the caps its registry entry names, inside the caller unless it holds `SpawnWindow` ([`tool_capsules/bound.rs:25`](../src/userspace/tool_capsules/bound.rs#L25 "check")); a tool of a tool tree also needs a parent with `LocalSign`, `ProcessSpawn` and the Terminal holder, with no waiver ([`tool_parent.rs:32`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_parent.rs#L32 "holds")) |
| `MkProcSpawn`, signed form | ELF, certificate, manifest, trailer | required plus granted optional, inside the caller; `SpawnWindow` waives nothing ([`child.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L45 "strict_missing")) |
| `MkProcSpawn`, local form | the tag of this machine over the image and the caps, under the local-build root while it is enrolled | the tagged caps plus console grants, inside `CoreExec`, `IPC`, `Memory`, `FileSystem` and the caller, who must hold `ProcessSpawn` ([`rules_admit.rs:64`](../src/security/local_build/rules_admit.rs#L64 "local_admit")) |
| `MkProcSpawn`, release form | ELF and a v5 path at slot 0 that folds to a release root the person enrolled; the caps asked must be exactly the pinned ones | the pinned caps plus console grants, inside the pinned caps within `LOCAL_CEILING` and the caller, who must hold `ProcessSpawn` ([`rules_release.rs:34`](../src/security/local_build/rules_release.rs#L34 "release_admit")) |
| `MkProcSpawn`, copy form | the ELF alone and no caps asked; its measurement must be the one the gate admitted for the caller this boot; refused to a caller holding `RegisterService` | what the program was installed with, inside the caller ([`copy_rule.rs:65`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/copy_rule.rs#L65 "admit_copy")) |
| a Linux guest, `MkForeignSpawn` or `MkForeignFork`, by a supervisor holding `ForeignExec` | a name; the supervisor maps the code | none ([`spawn_guest.rs:42`](../src/process/foreign/spawn_guest.rs#L42 "install_spawn")) |

On `MkCapsuleLoad`, a caller with `SpawnBroker` may name as parent a live
process whose call it is serving now
([`attested_parent.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L49 "attest")).
A local build reaches the file service alone
([`peers.rs:36`](../src/services/registry/peers.rs#L36 "LOCAL_PEERS")),
and its label `local.<prefix>.<n>` grants nothing
([`local_proof.rs:60`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L60 "label")).

## 5.3 Bounds

The first four bounds hold on every form of `MkProcSpawn`; the last holds on
`MkForeignSpawn`, `MkForeignFork` and guest threads. Each refusal is EAGAIN.

| Bound | Value |
|---|---|
| live children of one parent | 64 ([`child_bounds.rs:23`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L23 "MAX_LIVE_CHILDREN")) |
| live children of a tool | 4 ([`child_bounds.rs:25`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L25 "TOOL_CHILDREN")) |
| depth of the process tree | 16 ([`child_bounds.rs:29`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L29 "MAX_DEPTH")) |
| live copies of one program | 32 ([`copy_rule.rs:31`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/copy_rule.rs#L31 "MAX_LIVE_COPIES")) |
| guests of one supervisor, threads included | 1024 ([`room.rs:33`](../src/process/foreign/room.rs#L33 "MAX_GUESTS")) |

## 5.4 Limits

- A v5 trailer proves membership by a path fold alone; no STARK proof is
  checked, and every input to the leaf is public. A kernel built with
  `nonos-dev-attest` also takes a v4 trailer; a release build refuses that
  feature at compile time
  ([`src/profile_guards.rs:47`](../src/profile_guards.rs#L47 "nonos-dev-attest")).
- The trailer binds the required caps only. Optional caps the caller grants
  are not attested.
- Comments in `against_root.rs` say the vendor root takes only a v4 trailer,
  and one in `publisher_gate.rs` says a publisher capsule does; the code
  takes v5
  ([`against_root.rs:32`](../src/security/capsule_attest/against_root.rs#L32 "verify_against")).
- A local build or release app is attested under the slot of its root, never
  the vendor. Console grants widen it beyond what its tag or path names.
- A guest runs whatever its supervisor maps. No gate measures it; the
  `ForeignExec` capability of the supervisor is the only check.
- More: [processes and capsule spawn](kernel/processes-and-spawn.md).

## 5.5 Check it yourself

```
git ls-files '*/Capsule.mk' | wc -l     # 190 capsules
grep -n "MAX_LIVE_CHILDREN\|MAX_DEPTH" src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs
```
