# capsule_about: runtime and release

How the window starts and runs, how it fails, what it implements, its wire and state, its operating rules and its release gates.

## Runtime lifecycle

Launched as a desktop app through `nonos_app_skeleton::run`, which owns the
window, input and frame loop. It paints from a first sample of the kernel, starts a
worker that asks the TPM on the first tick, and samples again once a second
while the Proofs are on show. The window thread does not wait for the TPM: it
draws, scrolls and closes meanwhile, and says the document is not checked. When
no thread can be started nothing is asked, and the next tick tries again. Closing the window ends the process; it is
not a long-lived service and holds no server endpoint.

## Failure model

Every read that can fail is drawn as its failure, never as a pass. A call the
kernel does not answer gives `Unread`, and nothing is claimed from it. Records
that contradict each other give `Failed`
([`src/about/data/proofs/judge/chain.rs`](../src/about/data/proofs/judge/chain.rs)). What the kernel says about the
machine counts only from a kernel that is proven
([`src/about/data/proofs/judge/machine.rs`](../src/about/data/proofs/judge/machine.rs)). A list of programs that is full,
or a document that says its own list is not complete, is never whole. The admission of this window reads
"Verified" only for a window a proven kernel found in the release; "Enrolled here", "Not proven", "Signed, no
proof", "Not admitted" and "Unknown" never read as a pass.

## Current implemented surface

The four sections in [`src/about/section.rs`](../src/about/section.rs):

- Proofs, the section it opens on: the board, a page for each line, the list of
  programs with a page for each, and the code (`src/about/view/`,
  `src/about/ui/proofs/`). The mark over the board is filled by the share of the
  steps that are proven ([`src/about/data/proofs/judge/share.rs`](../src/about/data/proofs/judge/share.rs)).
- System: the image, the machine as it runs now, the devices the kernel counted
  at boot and where code and memory lie
  ([`src/about/sheet/system.rs`](../src/about/sheet/system.rs)). A boot without DMA protection says so here too, and so does one
  whose boot disk is not where the loader read it.
- This window: how the kernel admitted it, and the capability word on record for
  this pid in words. A bit the manifest neither requires nor offers is drawn as a problem
  ([`src/about/sheet/window.rs`](../src/about/sheet/window.rs)).
- Licenses: AGPL-3.0, its text, and what comes from others
  ([`src/about/sheet/licenses.rs`](../src/about/sheet/licenses.rs)).

Every size follows the window ([`src/about/ui/metrics.rs`](../src/about/ui/metrics.rs),
[`src/about/ui/proofs/sizes.rs`](../src/about/ui/proofs/sizes.rs)), and what is longer than the window scrolls
with a bar at its edge.

Every action has a key and is a button at the foot under the same name
([`src/about/ui/status_bar.rs`](../src/about/ui/status_bar.rs)).

## Wire format

The window defines no IPC message layout of its own. It speaks the `policy` and
`attest` service protocols as a client through `MkIpcCall`, and reads kernel
records through the attestation and `MkProcStat` syscalls. Its only output is
the painted surface; on a `capsule-serial-debug` kernel it also emits fixed
`[APP]` log lines through the optional Debug capability.

## State ownership

The window owns its UI state in its own memory: the active section, scroll
offsets, the open page, the last sample and the last answer of the TPM. The process table is read whole
([`src/about/data/verify/procs.rs`](../src/about/data/verify/procs.rs)), sized from the live count of the kernel, so the
Runtime count, the live checks and the list of programs cover every process. It owns
no persistent state and no shared memory beyond its surface.

## Operating rules

- Count the word the process table holds for this pid, not the mask the build
  declares; the declared `MASK`, with or without the optional `Debug`, is the yardstick of only the rule about this window ([`src/about/data/own.rs`](../src/about/data/own.rs)).
- Draw a pass only for `Proven`, and reach `Proven` only through a check that
  ran in this boot.
- Give every state that is not a pass its reason in words.
- Ask no transport anything; read the route and proofs from `policy` and the
  `attest` board, where only the transports post.
- Send the TPM a new random challenge each time, and nothing when there are no
  random bytes.
- Let no answer that settles nothing take the place of a document.
- Copy nothing without a press, and say that a copy names the machine before it
  is made.

## Release target

0.9.4.

## Release evidence

`userland/attest_doc_proofs` holds the rules of the judge, the check of the
document and the records of the kernel on the host, and `truth_tests` holds
every line in every state to a table of the word it may say. `userland/apps_proofs` (`about_*`) holds the pages, keys, pointer,
sizes, the badge rule and the present path. `userland/demo_screen_proofs`
(`proofs_*`) draws the screens. None of them is a boot: the values on a real
machine and an answer of a real TPM are seen only there.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x80001819`, Debug optional only.
- [ ] `attest_doc_proofs`, `apps_proofs` and `demo_screen_proofs` pass.
- [ ] On a machine with a TPM: the title, the document and `R`, and that the
      window scrolls while the TPM signs.
- [ ] On a machine without one: TPM document reads `No document`.
