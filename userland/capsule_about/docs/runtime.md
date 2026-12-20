# capsule_about: runtime and release

How the window starts and runs, how it fails, what it implements, its wire and state, its operating rules and its release gates.

## Runtime lifecycle

Launched as a desktop app through `nonos_app_skeleton::run`, which owns the
window, input and frame loop. On open it registers its surface, asks once for
the attestation document, and thereafter reads the kernel records each frame to
repaint the active section. Closing the window ends the process; it is not a
long-lived service and holds no server endpoint.

## Failure model

Every read that can fail is drawn as its failure, never as a pass. A process
table that does not list the window says so; an unanswered clock reads
"unavailable" on every Uptime row; a refused `MkAttestDoc` is shown as a
refusal. The Proofs board marks each half Holds only when everything under it
holds, Broken when any piece is broken, and Unknown otherwise, and Unknown is
never drawn as a pass ([`src/about/data/proofs/session/verdict.rs`](../src/about/data/proofs/session/verdict.rs)). The admission badge
shows "Verified" only for an admission under a proof;
"Signed, no proof", "Not admitted" and "Unknown" never read as a pass.

## Current implemented surface

The seven sections in [`src/about/section.rs`](../src/about/section.rs), painted by the screens under
`src/about/ui/screens/`: Overview (product, version, admission badge, headline
tiles), Proofs (`src/about/data/proofs/`), System (build, runtime, memory,
uptime from `MkProcStat`), Trust (the capability word the kernel recorded for
this pid, decoded, plus the trust chain), Verify (the self-checks under
`src/about/data/verify/`), Display (framebuffer size and present path,
[`src/about/data/present.rs`](../src/about/data/present.rs)) and Licenses (AGPL-3.0 and third-party texts).

## Wire format

The window defines no IPC message layout of its own. It speaks the `policy` and
`attest` service protocols as a client through `MkIpcCall`, and reads kernel
records through the attestation and `MkProcStat` syscalls. Its only output is
the painted surface; on a `capsule-serial-debug` kernel it also emits fixed
`[APP]` log lines through the optional Debug capability.

## State ownership

The window owns its UI state in its own memory: the active section, scroll
offsets and the snapshots it read this frame. The process table is read whole
([`src/about/data/verify/procs.rs`](../src/about/data/verify/procs.rs)), sized from the live count of the kernel, so the
Runtime count, the live checks and the proof board cover every process. It owns
no persistent state and no shared memory beyond its surface.

## Operating rules

- Count the word the process table holds for this pid, not the mask the build
  declares; the declared `MASK` is the yardstick of only Verify ([`src/about/data/own.rs`](../src/about/data/own.rs)).
- Never draw Unknown or a refusal as a pass.
- Ask no transport anything; read the route and proofs from `policy` and the
  `attest` board, where only the transports post.
- Keep the attestation challenge fresh on every open.

## Release target

0.9.2.

## Release evidence

`userland/attest_doc_proofs` holds the attestation-document format the kernel
signs and the verdict rule of the Proofs board on the host. `userland/apps_proofs`
(`about_tests`) holds the badge rule, the capability count and the present-path
choice.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x80001819`, Debug optional only.
- [ ] `about_tests` passes: badge rule, capability count, present path.
- [ ] `attest_doc_proofs` passes: document format and verdict rule.
