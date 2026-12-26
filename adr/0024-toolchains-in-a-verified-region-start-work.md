# ADR 0024, start work: the files of a person in and out of a root start

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024, record G1. Proposed; not built. It closes the gap
that a root start can read none of the files of the person who typed it.

## The gap

A root start is rooted in a tree of its program, and a rooted caller
reaches its root alone
([`userland/capsule_vfs/src/server/fs_gate/caller_root.rs:79`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L79 "CallerRoot::Rooted(root)")).
The Terminal, which is held to no root, reaches no path in any tool tree
([`tool_tree.rs:39`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L39 "pub fn tool_served")).
So `cc hello.c -o hello` typed in a home directory can neither read
`hello.c` nor write `hello` back, and no one can carry the files across:
the kernel picks the root inside install, after the program is staged
([`tool_finish.rs:54`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L54 "RUNS.fetch_add")),
and once the program is queued it may read its inputs before anyone could
lay them.

## Decision

1. **The starter names the root.** A root start of `MkToolchainStart`
   carries a word in the field `root`, 16 bytes of lowercase letters,
   digits and `-`. The kernel roots the run at `<tree>/t.<T>.<word>`, T the leader pid of the caller, in
   place of `<tree>/<boot>.<n>`
   ([`tool_trees.rs:107`](../src/security/local_build/tool_trees.rs#L107 "pub fn run_root")).
   This turns step 4 of the
   [route](0024-toolchains-in-a-verified-region-start-route.md) around:
   `root` is a word on a root start (EINVAL off the rule) and the working
   directory of the child on a chain start; a live run that holds that
   root is EEXIST at step 13.
2. **The starter lays the work first.** vfs gains one rule, `starter_work`
   beside `tool_reaches`: a caller held to no root whose sender pid is T
   may make, write, read, list, stat and rename paths at or below
   `<tree>/t.<T>.<word>/work`, for any tree of a bundle and any word; may
   make `<tree>/t.<T>.<word>`; and may remove that root and anything below
   it. Nothing else in a tool tree changes for it: it still cannot list a
   tree, reach a root of another pid, read or write a path of the root
   outside `work`, or move a path in from outside (both paths of a rename
   or a copy that writes must fall in the same `work`). T is the pid vfs
   stamps on the request; a start laid from a thread that is not the
   leader the kernel names is ENOENT, never another root. The Terminal
   copies the inputs there before the call by reading each and writing
   it, so the run gets no more than the person handed it. No link stands
   in a tool tree
   ([`userland/capsule_vfs/src/store/fdtable/links.rs:65`](../userland/capsule_vfs/src/store/fdtable/links.rs#L65 "pub fn link_place")).
3. **The kernel writes the directory.** The kernel writes
   `cwd=<root>/work` into the start header; a root start carries no
   directory. The header rule stays: no header word comes from `args` or
   `env`. A bundle program makes no root of its own, so the mkdir of a run
   directory of ADR 0006 is never asked; for a starter that laid no work,
   `cwd=` names a directory that is not there, and the program fails as on
   any missing directory.
4. **The starter takes the results.** After it has waited for the run,
   the Terminal reads what the run left in `work`, copies back only the
   outputs the person named, below, and removes the whole root, what the
   run wrote outside `work` too. The run cannot write into the directory
   of the person by any other path.
5. **Nothing is left.** A child of the chain still in its teardown may
   write after that removal; the Terminal removes its earlier roots of a
   tree after its next start there succeeds, when step 13 has found no
   process rooted in that tree. vfs removes every `t.<T>.*` root of a tree
   at each reap while pid T has ended, beside the handles of ended clients
   ([`reap.rs:35`](../userland/capsule_vfs/src/server/reap.rs#L35 "reap_now"),
   every [`REAP_GAP_MS`](../userland/capsule_vfs/src/store/fdtable/rooted/sweep.rs#L28 "REAP_GAP_MS")),
   so a late write is taken at the next reap, and at boot. The reclaim at
   the start of a run
   ([`run_start.rs:81`](../userland/capsule_vfs/src/server/fs_gate/run_start.rs#L81 "pub fn run_name"))
   names roots of the form `<boot>.<n>` alone, so it never takes the root
   of a Terminal. One service a tree still means one live root run a tree.

## What the Terminal does

- **Inputs.** Each `--in PATH` before the program name, a file or a
  directory. Without one, each word of the arguments that names an
  existing regular file relative to the working directory, never a
  directory, `.`, a name with a component that starts with `.`, or the
  word after `-o` or `--out`. A path with `..`, an absolute path, a link
  or a device is EINVAL; more than 4096 files, more than the names
  `NAMES_PER_OWNER`
  ([`budget.rs:40`](../userland/capsule_vfs/src/store/fdtable/budget.rs#L40 "NAMES_PER_OWNER"))
  leaves the Terminal, or more than 256 MiB in all is E2BIG; all before the
  call. A lay that fails midway, ENOSPC among the rest, removes the root
  and returns that errno, and nothing is started.
- **Outputs.** Each `--out NAME`, and the word after `-o`. A name is a
  relative path without `..`, at most 64 of them. After the run ends the
  Terminal copies each that is a regular file in `work` to the same name
  in its working directory, stopping at 256 MiB read whatever size it
  was told, and reports each that is missing, a link, a directory or too
  long without copying it. A copied program is a local build, as any file
  a person builds.
- **The word.** 16 random letters and digits a start, and never a word all
  of `-`, which the Terminal refuses before the call; so a later process that takes pid T after it
  wraps cannot name the root of an earlier T it was never told of: a caller held to no root cannot list a tool tree.

## Why not the alternatives

- **The kernel copies at install.** It would read as the Terminal and
  write as the run inside one request, the deputy relay the route
  refuses, and hold the one broker entry across a copy of unbounded time.
- **Root the run at the directory of the person.** A compiler fed hostile
  source would then reach the whole home of the person.
- **Hold the run until the Terminal copies.** A queued state the kernel
  does not have, with its own kill paths, for what laying the work before
  the call does without one.

## A chain

A chain child runs in the root of its starter (the
[clients](0024-toolchains-in-a-verified-region-start-clients.md) page),
so it reads the inputs and writes the outputs of the run that started it;
`starter_work` serves the root start alone.

## Tests and planted reverts

| Unit | Test | What it proves | Planted revert it catches |
|---|---|---|---|
| S5 | `fs_proofs/src/vfs_starter_work_tests.rs`; the code of each refusal in `vfs_start_errno_tests.rs` | pid T makes and writes `<tree>/t.<T>.<w>/work`, lists and reads it back; ENOENT, the answer of the tool gate, for `t.<U>.<w>` of another pid, a list of the tree, a path of the root outside `work`, a rename or copy from outside `work` into it; EACCES, from the rooted gate, for a rooted caller | the pid taken from the payload, not the sender |
| S5 | same file | after pid T ends, a reap removes every `t.<T>.*` root, and a write after it is taken by the next | the sweep made of links alone |
| S5 | same file; the code of each refusal in `vfs_start_errno_tests.rs` | pid T removes its root and what lies outside `work`, but reads or writes nothing outside `work`; a request from a thread of T that is not T is ENOENT; in a tree with no bundle `starter_work` grants nothing | the tgid looked up from the sender |
| S7 | `kernel_proofs/src/syscall/microkernel/toolchain_start_tests.rs`, more | a root start roots the run at `<tree>/t.<T>.<word>` with `cwd=<root>/work` in the header; a word off the rule is EINVAL; a live run of the same root is EEXIST | the root taken from `run_root` |
| S9 | `terminal_line_proofs/src/shell/toolchain_work_tests.rs` | inputs from `--in` and from the arguments; `..`, absolute, links, bounds and a root word all of `-` refused before the call; only named regular outputs copied back | every file of `work` copied back |
| S9 | same file | `.`, a directory, a hidden name and the word after `-o` are no default input; a lay that fails midway leaves no root; an output past 256 MiB read is not copied; the root is removed after the wait | a directory taken as a default input |
