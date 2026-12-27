# capsule_about

## Role

`capsule_about` is the window named Proofs, with service `app.about`: what this
boot proved, what it did not, and why. It is a GUI app on `nonos_app_skeleton`,
a 1280 by 720 surface (`WIN_W`/`WIN_H` in `src/about/ui/metrics.rs`), with four
sections: Proofs, System, This window and Licenses
(`src/about/section.rs`). It reads the records of the kernel and draws
conclusions from them; it reaches no transport. The apps are described in
[docs/using/apps.md](../../docs/using/apps.md), and this window for the person
who uses it in
[docs/using/proofs-window.md](../../docs/using/proofs-window.md).

```text
nonos_app_skeleton::run  (window, input, frame loop)
    |
    v
data/proofs/read    MkBootAttest, MkAttestStatus, MkAttestPolicy   the boot chain
                    MkAttestEntries, MkProcStat                    the programs
                    MkAttestDoc on a worker, a random challenge    the TPM document
                    MkIpcCall to policy and attest                 the network route
    |  Facts and the raw document
    v
data/proofs/check   the document, by the steps of nsh_attest       Signed
    |
    v
data/proofs/judge   pure: Facts and Signed to a Board              tested on the host
    |                 a Step for each line, a Row for each program, a Verdict
    v
view                which page is open, what is chosen, when the TPM is asked
    |
    v
ui/proofs           the board, the lists, the pages, the code

data, state         the reads of the other sections
    |
    v
sheet               System, This window, Licenses as plain lines
    |
    v
ui/sheet            a title, a label on the left, a value on the right
```

The rule of the judge is that a state is `Proven` only through a check that ran
in this boot. `NotChecked`, `NotCovered`, `Stated` and `Unread` are states of
their own, each with its reason, and no default leads to `Proven`
(`src/about/data/proofs/judge/state.rs`).

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state, rules and release](docs/runtime.md)

## Explicit non-goals today

The window settles only the claims it can read directly. It reaches no
transport and uses no network or filesystem access. A claim it cannot settle
has its own line with the reason, as the rollback check does. It changes
nothing on the machine.

## Verification

- Build: `make nonos-mk-about`; sign: `make nonos-mk-about-sign`. The kernel
  mirror is `src/userspace/capsule_about`.
- Host proofs: `userland/attest_doc_proofs` (every rule of the judge and of the
  document check), `userland/apps_proofs` (`about_*`: pages, keys, pointer,
  sizes) and `userland/demo_screen_proofs` (`proofs_*`: the drawn screens
  against their goldens).
- Mutants: `tools/nonos-host-mutants` over `verification/host_mutants/ui-about-proofs.json`,
  `ui-about-answers.json` (the three answers) and `ui-about-live.json` (Check it
  yourself).
- Static gate: `bash nonos-ci/run-static-checks.sh`.
