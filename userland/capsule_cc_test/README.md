# cc-test

A development tool: clang and ld.lld of LLVM 21.1.8, built for NONOS by
`userland/nonos_llvm`, in one program as libraries. It writes the toolchain
and the files it carries under `/tmp/cc`, then compiles and links hello
world and the SQLite amalgamation, checks each program as the loader of the
kernel takes it, and runs them, one record a step and a SUMMARY line.

```
cc-test             every step
cc-test N           from step N, in a fresh run
```

Each start is one run: the runner makes its run directory, the root the
kernel gives the start below `/tmp/cc`, by one exclusive mkdir, writes the
carried files under its `tool/`, and removes the run at its end. A run
directory already there ends the start with exit 2; there is no resume.

| | |
|---|---|
| Program | `target/upstream-cc-test/bin/cc-test` (`userland/nonos_llvm/build.sh`) |
| Ports | 5262 service, 5263 reply |
| Capabilities | CoreExec, IPC, Memory, FileSystem; Debug for the serial console |
| Images | development images alone (`nonos-capsule-cc-test`, `nonos-dev-attest`) |
| Architectures | x86_64 alone (`nonos-ci/arch-reach/capsules.txt`) |

The run steps record the errno `posix_spawn` gives on NONOS, as the tool
holds no ProcessSpawn and a program it linked carries no signature; the
proposal of `adr/0006-clang-lld-image-bound.md` covers them.

The steps file of a booted run is `userland/nonos_llvm/test/cc-test.steps`,
its Linux reference `userland/nonos_llvm/test/cc-test.expected`, and
`python3 -m nonos_libc_compare LINUX SERIAL --suite cc` compares the two.
