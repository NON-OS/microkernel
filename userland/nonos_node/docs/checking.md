# nonos_node: checking node

How the built node is checked, which tests make up the subset, and what is
not built.

## Checking node

Right after configure, before any compiling, `build-node.sh` runs
`python3 -m nonos_node.linked` over the makefiles configure wrote
(`tools/nonos_node/linked.py`): it reads every object of
`node.target.mk` and of each static library of the target it links, and
refuses the tree when node would link `compiler/pipeline.o`,
`compiler/turbofan-enabled.o`, the baseline compiler, an object of
`maglev`, `wasm` or `trap-handler`, or lacks `compiler/turbofan-disabled.o`.

`check-native.sh [build-out [arch]]`, which `build-node.sh` runs last,
holds three things with `tools/nonos-native-check`: no member of any static
library of the target, nor `libuv.a`, traps by itself; `node` is a static
PIE with relative relocations only, whose every trap is the function of
that name in the NONOS C library; and the jitless settings of [No JIT and no fault handler](building.md#no-jit-and-no-fault-handler).

Checked without building node:

- `python3 -m unittest discover -s tools/nonos_node -t tools -p 'test_*.py'`:
  the pins, the unpack, the patch series and `configure.args`, the check
  of the makefiles (`linked.py`, over made makefiles) and the rule of the
  test subset.
- `cd tools && python3 -m nonos_node.apply`: the series applies with no
  fuzz to the files it changes in the pinned tarball.
- `test/check-native-test.sh NONOS_MUSL WORK`: a made tree passes
  `check-native.sh`; a trapping member, a node linked for the build
  machine, Turbofan configured and the fault handler of node are each
  refused.
- [`test/run-parallel-test.sh`](../test/run-parallel-test.sh): the runner of the subset gives each made
  test its verdict, with the node of the build machine.

## The test subset

[`test/node-parallel.txt`](../test/node-parallel.txt) lists the tests of `test/parallel` in the pinned
release that one node can run with no child process, no network beyond
loopback IPv4, no inspector, no compiler, no `Intl`, and only flags a
Worker takes: 3278 of the 5157 files there. The rule is in
`tools/nonos_node/parallel.py`, and `python3 -m nonos_node.parallel`
writes the list. The upstream runner starts a node per test, and NONOS has
no fork, so [`test/run-parallel.js`](../test/run-parallel.js) runs each test in a Worker of its own,
one after the other, and judges it as tools/test.py in the Node tree judges a process.
[`test/node-test.steps`](../test/node-test.steps) drives a booted image through `node --version`,
`process.versions.v8`, the jitless check and the subset.

The rule keeps tests that watch files, make links or change owners. The C
library has no case for `inotify_init1`, `link` and `symlink` are EPERM, and
`chown` and `fchown` to another owner are EPERM (see the libuv [tests](tests.md#tests)), so those
tests are predicted to fail;
the list does not mark which they are.

## What is not built

- No node has been built from `build-node.sh`, for either machine, and no
  part of it has run on a booted NONOS. The capsule that carries node and
  the packages drive with the test tree are not part of this directory.
- **Memory.** V8 reserves address space with a PROT_NONE mapping and
  commits parts of it with `mprotect`, which the C library serves for a
  range it mapped PROT_NONE. It gives memory back with a fixed PROT_NONE
  mapping over a live range (`OS::DecommitPages` in
  `deps/v8/src/base/platform/platform-posix.cc`). The C library now serves
  that call when the range lies in ranges it mapped from one MkMmap range:
  it unmaps the range and maps it again zeroed and PROT_NONE at the same
  address, under the lock every mmap, munmap and mprotect of the process
  takes, so no other thread is handed the range in between
  ([`userland/nonos_musl/overlay/src/nonos/map.c:47`](../../nonos_musl/overlay/src/nonos/map.c#L47 "replace")).
  A decommitted range is PROT_NONE to the library again, so a later commit
  by `mprotect` is served too. Still refused: a fixed mapping over a range
  not all from one MkMmap range (ENOMEM). `mprotect` of a writable range
  back to PROT_NONE is served by MkMprotect, which keeps the frames and
  their contents
  ([`userland/nonos_musl/overlay/src/nonos/protect.c:47`](../../nonos_musl/overlay/src/nonos/protect.c#L47 "__nonos_trap")). A thread that
  reads the range while it is replaced faults, where on Linux it reads the
  old or the new pages. A PROT_NONE mapping on NONOS is backed by frames,
  so a reservation costs its size. These are host tests of the C library
  against a fake kernel (`userland/nonos_musl/test/fake`), a prediction
  until a booted run.
- **Child processes.** `child_process` goes through `uv_spawn`, which
  forks. On NONOS it needs a `posix_spawn` path in libuv, and reaches signed
  capsules only.
