# NØNOS builds NØNOS

Real defects in this tree, each a project the agents fix with no help: its `PROMPT`, its
`BASE` (the repository paths the fix starts from) and the sealed test that decides it, the
check the CI of the tree would run. A shipped fix is written back with `forge apply` and the
the checks of the tree are run over it before it is committed.

| Project | Defect | Sealed test |
|---|---|---|
| 01-libc-user-warnings | `userland/libc` built for `aarch64-nonos-user` warns six times: its x86_64-only clock page path is compiled and unused | `cargo check` for both user targets, offline, no warning, no lint silenced |

```sh
RUSTUP_HOME=... CARGO_HOME=... forge check <project> <scratch> --repo . --tools <rustup home>,<cargo home>
RUSTUP_HOME=... CARGO_HOME=... forge run <project> <run> --repo . --tools ... --approve <root> ...
forge apply <project> <run> --repo .
```

`forge check` runs the sealed test on the starting code first: it fails there, for the reason the
prompt gives, so the test asks for the fix and nothing else.
