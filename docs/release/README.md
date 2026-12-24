# Release pages

This directory holds the release notes of every NONOS release, the gates a release must pass
before it ships, and the pages on how a sealed release is checked. A release page states only
what its evidence shows; the evidence itself is under
[`docs/release-evidence/`](../release-evidence/README.md). 0.9.4 is a pre-release: 3 of its 323
gate rows have passed ([gates](0.9.4-gates.md)).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    rows["0.9.4 rows by part"]:::ring3
    gates["0.9.4 gates"]:::ring0
    evidence["release-evidence"]:::trusted
    notes["release notes"]:::ring3
    seal["next-seal"]:::trusted
    harden["nonos-harden"]:::refused
    rows -->|"roll up to"| gates
    evidence -->|"backs a passed row"| gates
    gates -->|"status quoted in"| notes
    seal -->|"what the seal signs"| notes
    notes -->|"sealed image checked by"| harden
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

The text a tagged release shows on its download page is
[`.github/RELEASE_NOTES.md`](../../.github/RELEASE_NOTES.md), which the publish job reads as the
release body ([`release.yml:145`](../../.github/workflows/release.yml#L145 "body_path")) and marks
a pre-release ([`release.yml:144`](../../.github/workflows/release.yml#L144 "prerelease")).

## Releases

| Release | What its pages are | Pages |
|---|---|---|
| 0.9.2 | release notes in nine parts | [0.9.2.md](0.9.2.md), the index; [what is new](0.9.2-what-is-new.md), [networking and privacy](0.9.2-networking-and-privacy.md), [isolation and the kernel](0.9.2-isolation-and-the.md), [supported hardware](0.9.2-supported-hardware.md), [using NONOS](0.9.2-using-nonos.md), [hardware](0.9.2-hardware.md), [security limits](0.9.2-security-limits.md), [building and developing](0.9.2-building-and-developing.md), [upgrade notes](0.9.2-upgrade-notes.md); [changelog](../../CHANGELOG-0.9.2.md) |
| 0.9.3 | release notes in five parts, with an evidence directory | [0.9.3.md](0.9.3.md), the index; [what is new](0.9.3-what-is-new.md), [supported hardware](0.9.3-supported-hardware.md), [known issues](0.9.3-known-issues.md), [security limits](0.9.3-security-limits.md), [upgrade notes](0.9.3-upgrade-notes.md); [changelog](../../CHANGELOG-0.9.3.md); [evidence](../release-evidence/0.9.3/README.md) |
| 0.9.3.5 | the source as it landed on main, development state, BETA | [0.9.3.5.md](0.9.3.5.md) |
| 0.9.4 | pre-release, not yet gated | [release notes](../../.github/RELEASE_NOTES.md); [what is new](0.9.4-what-is-new/README.md), one page per area; [changelog](../../CHANGELOG-0.9.4.md); [evidence](../release-evidence/0.9.4/city-design-shots/README.md) |

## The 0.9.4 gates

| Page | What it holds |
|---|---|
| [0.9.4-gates.md](0.9.4-gates.md) | the status words, what a passed row needs, the last gate run, and the base rows (S1 to S4, BOOT, the operating system, runtimes) |
| [0.9.4-gates-ai.md](0.9.4-gates-ai.md) | the thought, Tide and agents |
| [0.9.4-gates-city.md](0.9.4-gates-city.md) | the City and design, Memory, Vault, the Mesh, NOX and the Agora |
| [0.9.4-gates-proofs.md](0.9.4-gates-proofs.md) | proofs, privacy, hardware and comparisons |
| [0.9.4/](0.9.4/README.md) | all 323 rows, one page per part, each row with its gate and area |
| [0.9.4-tide-ladder.md](0.9.4-tide-ladder.md) | how the Tide B rows are run, one machine class at a time, on an x86-64 KVM host |

The gate for one commit is `tools/kvm-host/gate.sh <commit>`: static checks, `make dev-image`,
`make selftest` and the city image booted with screendumps
([`gate.sh:14`](../../tools/kvm-host/gate.sh#L14 "selftest")).

## Sealing and checking a release

| Page | What it holds |
|---|---|
| [next-seal.md](next-seal.md) | the changes on main since 0.9.3.5 that the next trust seal must take in: capsule grants and the proof corpus root |
| [release-day.md](release-day.md) | every step of a release seal in order, what each reads, and `tools/nonos-release-dry-run`, which judges them with throwaway keys |
| [nonos-harden.md](nonos-harden.md) | `nonos-harden check`: the host command that runs the verifiers of the tree over one sealed release and prints GO or NO-GO |
| [nonos-harden-verdict.md](nonos-harden-verdict.md) | the verdict format `nonos-harden-verdict/1`, its signature with your own key, and its proofs |

## Evidence

| Directory | What it holds |
|---|---|
| [release-evidence/0.9.3/](../release-evidence/0.9.3/README.md) | one record per run behind the 0.9.3 notes: boots, gate boots, drivers, Linux windows, the Terminal, kernel update |
| [release-evidence/0.9.4/](../release-evidence/0.9.4/city-design-shots/README.md) | the City design shots of a development image at 1080p and 4K |

## Limits

- No 0.9.4 image is sealed and no 0.9.4 release is published: REL-5 and REL-6 are open
  ([security.md](0.9.4/security.md)).
- 0.9.3.5 has no evidence directory and no page of its own beyond [0.9.3.5.md](0.9.3.5.md).
- A gate row is passed only with a commit on main, the image sha256 and the log of the run;
  pages here quote rows, they do not pass them ([gates](0.9.4-gates.md)).

## Check it yourself

```
grep -n 'Passed today' docs/release/0.9.4-gates.md
grep -E '^\| [A-Z][A-Za-z0-9.-]* \|' docs/release/0.9.4/os.md | grep -vc '^| Row |'
ls docs/release-evidence/0.9.3 docs/release-evidence/0.9.4
```
