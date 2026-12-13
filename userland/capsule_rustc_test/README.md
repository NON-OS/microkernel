# rustc-test

A development tool: rustc of the pinned nightly, built for NONOS by
`userland/nonos_rustc`, in one program as a library, with cargo and
rust-lld beside it. It writes the toolchain and the files it carries under
`/tmp/rustc`, compiles, links and runs hello world, then builds ripgrep
15.2.0 from its sources and the vendored crates its `Cargo.lock` pins with
cargo, offline, and runs it on a fixture, one record a step and a SUMMARY
line. It is also the rustc cargo starts: `rustc-test SYSROOT/bin/rustc
ARGS` when it carries a toolchain, the sysroot read from that path, else
`rustc-test rustc ARGS`.

```
rustc-test          every step
rustc-test N        from step N, in a fresh run
```

Each start is one run: the runner makes its run directory, the root the
kernel gives the start below `/tmp/rustc`, by one exclusive create, writes
the carried files under its `tool/`, and removes the run at its end. A run
directory already there ends the start with exit 2; there is no resume.

| | |
|---|---|
| Program | `target/upstream-rustc-test/bin/rustc-test` (`userland/nonos_rustc/build.sh`) |
| Ports | 5264 service, 5265 reply |
| Capabilities | CoreExec, IPC, Memory, FileSystem; Debug for the serial console; no network |
| Images | development images alone (`nonos-capsule-rustc-test`, `nonos-dev-attest`) |
| Architectures | x86_64 alone (`nonos-ci/arch-reach/capsules.txt`) |

The steps that start a program (the link, cargo and the build scripts it
starts, the programs built) record the refusal they meet on NONOS, as the
tool holds no ProcessSpawn and a program it linked carries no signature;
the proposal of `adr/0006-clang-lld-image-bound-rustc.md` covers them.

The steps file of a booted run is `userland/nonos_rustc/test/rustc-test.steps`,
its Linux reference `userland/nonos_rustc/test/rustc-test.expected`, and
`python3 -m nonos_libc_compare LINUX SERIAL --suite rustc` compares the two.
