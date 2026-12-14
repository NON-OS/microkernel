# Proposals

A proposal here is a page written before the code: it sets out a change that is not made, what
exists today that it builds on, and the questions a person must decide first. Each page states its
own status in its first lines, and a proposal on the trust path is written down and not made
([go build](go-build-on-a-booted-image.md)). Nothing on these pages counts as built or gated
until a release row or its evidence says so.

## Status words

The pages use these words, each in a `Status:` line at the top of the page.

| Word | What the page means by it | Example |
|---|---|---|
| proposal | an idea with its case; nothing built, deployed, scheduled or sent upstream | [NOX market](nox-marketplace.md), [tier 3 target](rust-tier3-target.md) |
| design proposal | a design for a decision someone named must take, often tracked by an open release row; nothing built | [MkDevRun](mk-dev-run.md), row O-K14 ([os rows](../release/0.9.4/os.md)) |
| plan | an ordered set of units with costs; some units built, the rest not | [native runtimes](native-runtimes-plan.md) |

The pages under the native runtimes plan carry no `Status:` line of their own. Most say what was
done in a section `Before 2026-12-14`; the table quotes that section, or says the page has none.

## The proposals

| Page | What it proposes | Status the page gives |
|---|---|---|
| [go build on a booted image](go-build-on-a-booted-image.md) | the four things between the go tools built for `nonos/amd64` ([`build-tools.sh:41`](../../userland/nonos_go/build-tools.sh#L41 "GOOS")) and a booted `go build` | design proposal; nothing built; row O-R11 |
| [MkDevRun](mk-dev-run.md) | `nonos dev run`: start a program this machine built, joined to the Terminal, inside `LOCAL_CEILING` ([`rules_admit.rs:39`](../../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")) | design proposal, planned for 0.9.5; nothing built; row O-K14 |
| [Native runtimes plan](native-runtimes-plan.md) | R, Swift, Dart, .NET and Julia as native programs, ranked by value over cost in units | plan; R and the first Swift unit built, the rest not |
| [Native runtimes: the gaps](native-runtimes-gaps.md) | what the C library and kernel refuse that each runtime asks for | reference page of the plan; no status line |
| [R: the route](native-runtimes-r.md) | R 4.6.2 with flang on the build machine and flang-rt for NONOS | R1 can be built and committed; its booted run is a guest job the plan does not count on |
| [R1: the unit](native-runtimes-r-unit.md) | every file R1 adds or changes, and its recipe | specification of R1; no status line |
| [R1: the runner](native-runtimes-r-runner.md) | the R test files `r-test` carries and how it runs each | specification of R1; no status line |
| [R1: tests and reverts](native-runtimes-r-tests.md) | what R1 runs, must catch, and where the capsule is named | until the booted run, every NONOS outcome of R1 is a prediction |
| [Swift](native-runtimes-swift.md) | Embedded Swift first (S1, S2), then the standard library (S3 to S7) | S1 built and checked on the host; no booted run recorded |
| [Dart](native-runtimes-dart.md) | AOT only, the snapshot linked into one program, six units | D2 and D3 built; no booted run recorded |
| [.NET](native-runtimes-dotnet.md) | NativeAOT with its runtime built for NONOS, seven units | no: N1 is a probe, no booted run; N2 not tried |
| [Julia](native-runtimes-julia.md) | why no Julia route is native without code written at run time | blocked; an ADR first; "No" before 2026-12-14 |
| [NOX market](nox-marketplace.md) | a market for work run in a declared box with a receipt over a 240-byte sealed record ([`record.rs:20`](../../src/process/foreign/seal/record.rs#L20 "RECORD_BYTES")) | proposal; nothing built, deployed or scheduled |
| [Seller enrollment](nox-marketplace-seller-enrollment.md) | who vouches that the machine of a seller is real NONOS hardware, at scale | design proposal; nothing built; blocks nothing that ships first |
| [Tier 3 Rust target](rust-tier3-target.md) | `x86_64-unknown-nonos` and `aarch64-unknown-nonos` under the Rust target tier policy | proposal; nothing sent upstream |
| [Spare-slot updates](self-update-slots.md) | fetch, check, install to a spare slot and fall back on a failed boot test; today the loader reads one kernel ([`load_kernel_binary`](../../nonos-bootloader/src/loader/file/load.rs#L72 "load_kernel_binary")) | proposal; nothing built |

## Limits

- A proposal is not a commitment: no page here is scheduled unless a release row names it
  ([os rows](../release/0.9.4/os.md), [os-apps rows](../release/0.9.4/os-apps.md)).
- The plan page says only R and the first Swift unit are built
  ([plan](native-runtimes-plan.md)), while the Dart page records D2 and D3 built, in
  [`userland/nonos_dart`](../../userland/nonos_dart/README.md); the unit pages are the later word.
- No unit of the native runtimes plan has a booted run; every NONOS outcome on those pages is a
  prediction ([plan](native-runtimes-plan.md)).

## Check it yourself

```
grep -n '^Status:' docs/proposals/*.md
grep -n -A6 '^## Before 2026-12-14' docs/proposals/native-runtimes-*.md
grep -n 'O-R11\|O-K14' docs/release/0.9.4/os-apps.md docs/release/0.9.4/os.md
```
