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

The link, cargo and the rustc probes run in rustc-test and start nothing.
A build script or a program a step built has no certificate, so std, in
this rooted tool, starts it through the tool form, rooted at a directory
of its own ([`run.rs:8`](../nonos_rustc/drive/run.rs#L8 "tool form")).
rustc-test holds ProcessSpawn and LocalSign on a development kernel alone
([`lang_tests.rs:102`](../../src/userspace/tool_capsules/lang_tests.rs#L102 "tool_start_caps")),
as `adr/0006-clang-lld-image-bound-rustc.md` decides; a refusal is the
reason of the step.

The steps file of a booted run is `userland/nonos_rustc/test/rustc-test.steps`,
its Linux reference `userland/nonos_rustc/test/rustc-test.expected`, and
`python3 -m nonos_libc_compare LINUX SERIAL --suite rustc` compares the two.
