# ADR 0024, start chain: a program of the own bundle, started by a run

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024. Accepted with conditions after its security review, each met on these pages; not built. It is the
bound the [trust](0024-toolchains-in-a-verified-region-trust.md#at-start)
page asks for the children of `cargo` and `cc` past the 16 MiB of the
spawn class.

## What it is for

`cargo` starting `rustc`; `cc` starting `clang`, `lld` or `ld`; `go`
starting `compile`, 29 815 076 bytes. Each is a program of the bundle of its
starter, signed, with a row in the release table. A build script, a proc
macro host or a program the build wrote has no row and never starts this
way: it is a local build
([bounds](0024-toolchains-in-a-verified-region-start-bounds.md#the-local-form)).
The ceiling holds on every kernel, so a bundle program holds no
ProcessSpawn or LocalSign on a development kernel either: the tool-form
children of ADR 0006 are not open to it there.

## The chain

A root start writes a chain record into the record of its run, with the
tool mark and before the pid is queued
([`tool_finish.rs:55`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L55 "run_root")):
`Chain { record, account, state }`. `record` is the index of the bundle
among the baked records, whose order the build fixes, never an index of the
list of the disk; `account` is the stage account of the Terminal of the
root start, an `Arc` taken from its process then; `state` is an
`Arc<ChainState>`, one cell for the whole chain, holding the token, from a
counter never reused in a boot, and `spent`, false. Each run carries its
depth, 0 for the root. A chain start writes the same two `Arc`s and the
depth of its starter plus one. A thread copies the record, and the copies
share the one cell; nothing clears it.
No other start writes one, so a local build has none.

Step 6 compares the bundle name of the row with the name of the record at
`record`; step 7 finds the placed bundle of that name. The `tool_tree` of a
chain run is the tree it is rooted in, the tree of the root run, not the
tree of its namespace. Each reader of it holds with that: `trees()` of
`rules_path.rs` lets only a run rooted in the tree root a child there; the
named form, which reads the pack of the tree, is EPERM before it, as its
gate asks LocalSign and ProcessSpawn, which the ceiling never gives, and a
tree of a bundle has no pack; vfs reads the tree from the root alone.

## The rule

| Bound | What holds | Refusal |
|---|---|---|
| who | the caller is rooted, carries the tool mark and a chain record, and is no local build: `Form::ToolchainChild` | EPERM |
| which | the bundle of the row is the bundle of the chain | EPERM |
| spent | the chain is not spent | EPERM |
| root first | no live reservation of a root start younger than 1 s, below | EAGAIN |
| depth | the depth of the caller is below 2: at most three runs deep, `cc`, `clang`, a linker | EPERM |
| live | fewer than 4 live runs of the chain past the root, counted from the process table by token at step 3 and again at step 18 ([`child_limits.rs:89`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L89 "live_children")) | EAGAIN |
| root | the kernel roots the child at the root of the caller, and `root` carries its working directory, an absolute path at or below that root, at most 255 bytes, written as `cwd=` ([clients](0024-toolchains-in-a-verified-region-start-clients.md)) | EINVAL |
| reclaim | the child makes no root of its own; the reclaim at the start of a run ([`run_start.rs:49`](../userland/capsule_vfs/src/server/fs_gate/run_start.rs#L49 "pub fn run_start")) names run names of its own tree, and a root start of the row waits at step 13 while any process rooted in that tree is left, so no reclaim takes a root a child holds | EAGAIN |
| name | a free child pair, `tool.Q.<k>` and `endpoint.tool.Q.<k>.reply` for k from 0 to 3 | EBUSY |
| caps | the manifest within the ceiling, and within the caller by `strict_missing`, with no waiver | EPERM |

The child shares the root of its starter, so it reads what its starter
made and writes where its starter reads. The parent of a chain run is its starter, which can
wait for it and end it; it takes no child place, and ends with its starter
as a root run does
([ends](0024-toolchains-in-a-verified-region-start-ends.md#the-run-ends-with-its-starter)).
A chain ends one level at a time when its root run ends. `agrees` gains a
chain case: the bundle of the tree of the namespace of Q is the bundle of
the tree the run is rooted in. The rooted rule of the
[table](0024-toolchains-in-a-verified-region-start-table.md#the-rule-of-the-rooted-gate)
page then gives the run that bundle alone; the runs of one chain share
one root, and reach no run of another chain.

## The route entry

A chain start is charged to the account of the Terminal in the broker
class, reached by the `Arc`, never to the run: a run of its own account
would double the share of one person. The one entry of the route serves
chains and root starts, so a hostile run could hold it with chain starts.
Three rules bound that:

- **Root starts first.** One reservation slot, beside the books, holds the
  tid of one asker. The books keep `route_free_at`, the time the last entry
  of the route was freed. A root start that finds the entry held at step 9
  or 11 takes the slot when it is empty, its tid dead, or it has lapsed, and
  answers EAGAIN. The slot holds while any entry of the route is `Live` or
  `Dying`, and for `ROOT_WAIT_MS`, 1 s, after `route_free_at`, so it never
  lapses during a stage. It clears when its tid takes the entry at step 11,
  when it lapses, and at once at the death of that tid, beside the claim on
  the hashes ([`forget.rs:41`](../src/process/exit/forget.rs#L41 "forget_claims")).
  While it holds, step 3 and step 11, under the lock of the books, answer
  EAGAIN to every chain start and to every root start of another tid: the
  freed entry goes to the tid of the slot first.
- **Callers wait.** `mk_toolchain_start` in libc, for the Terminal, and
  the chain clients of the clients page retry EAGAIN themselves, after
  20 ms, doubling to at most 1 s, and give EAGAIN back after `ROOT_RETRY_S`.
  So cargo, cc and go see a slow start, not a failure.
  `ROOT_RETRY_S` is 140 s, provisional: 256 MiB read at 4 MiB/s, a figure
  for the slowest medium, a USB 2 stick under TCG, which S10 measures, is
  64 s, and the zeroing of `finish` as long again. S10 measures the worst
  stage whole, stage, verified spawn, the loader map of 256 MiB and the
  zeroing on the ticks of the drain, and the cap becomes twice that.
- **Asking again.** A tid whose reservation lapsed may take it again at
  once, so a person who retypes is never refused.
- **A killed stage spends the chain.** The entry of a chain stage holds a
  reference to its `ChainState`. `make_dying` sets `spent` in that cell
  itself ([`books.rs:80`](../src/syscall/microkernel/capsule_load/stage/books.rs#L80 "make_dying")),
  on the orphan of finalize and the stale reclaim of a later take alike, and
  hands the reference back with the records, dropped with the lock let go.
  No run or thread of the chain then makes another chain start, EPERM:
  however many threads a run kills, one orphan, one `Dying` entry.
- **The rate.** A chain start counts against the rate of the account of
  the Terminal, `STAGE_RATE`, 8 stages a second, as every staged call does.

Root starts can delay, and while they keep coming starve, the chains of
another Terminal: each reservation holds chains back for the busy time of
the route plus 1 s, and a person who starts compilers in one Terminal again
and again slows a build in another. That is the price of putting the start
a person typed first.

**The cost for Go.** At most 4 live chain runs, one stage at a time, no
cache fill, and `compile` staged again for each package. A `go build` that
runs more than 4 at once waits in its client for a child it waited for;
`GOFLAGS=-p=4`, passed as any exported variable, keeps it from waiting.

Its tests are on the [tests](0024-toolchains-in-a-verified-region-start-tests.md#the-chain) page.
