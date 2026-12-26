# ADR 0006: the third security review, its findings and the conditions

Part of [ADR 0006](0006-clang-lld-image-bound.md), status accepted
with conditions after the third security review.

The third security review accepted the revision with conditions. It found
no escalation of capabilities: the tool form, the LocalSign mask and the
routes table close every start route of a rooted tool, and children are
held to `LOCAL_CEILING` within the caps of the tool and to the peers of a
local build. It found one major gap, the owner clause of a tool tree, and
four minor ones. Each finding was checked again against the code on main,
by file and line; all hold. Implementation lands one condition set at a
time, each with its tests.

## Findings

**T1, major: the owner of a tool tree is whoever holds its name.** Holds.
The owner check asks the registry for the name and port afresh each time
([`owned.rs:31`](../userland/capsule_vfs/src/server/fs_gate/owned.rs#L31 "owns"),
[`userland/capsule_vfs/src/server/fs_gate/live.rs:34`](../userland/capsule_vfs/src/server/fs_gate/live.rs#L34 "fn owner")).
A signed-form child takes the first free service slot of its manifest
([`child.rs:46`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L46 "slot::free")),
the name rule lets a program of the namespace take `tool.cc-test`
whether or not the entry of
[`baked_apps.rs:95`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs#L95 "tool.cc-test")
is built in
([`admit_loaded`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/name_rule.rs#L52 "admit_loaded")),
and the manifest of cc-test asks FileSystem and that endpoint
([`Capsule.mk:23`](../userland/capsule_cc_test/Capsule.mk#L23 "tool.cc-test"),
[`Capsule.mk:27`](../userland/capsule_cc_test/Capsule.mk#L27 "0x59")).
So a holder of ProcessSpawn and FileSystem with the dev-sealed artifacts
starts an unrooted copy that owns all of `/tmp/cc`, lists it, makes the
next run directory with a planted sysroot, headers or sources, and exits;
the next run of the person uses it. No escalation, but the claims of
attribution and consent fail. Response: a tool tree has no owner clause;
the kernel client (0) is held to the root of the pid it acts for, since
vfs then exempted sender 0 from the root check ([sender 0](0006-clang-lld-image-bound-root-sender-zero.md) holds it
on every request, [`caller_root.rs:79`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L79 "within"));
the names check of the signed form refuses the names of a tool tree, so
a copy cannot hold the endpoint the registered tool needs; and the tool
makes its run directory by an exclusive create and ends on EEXIST (root
page, rules 1 and 2).

**T2, minor: the data volume bypasses the root.** Holds. The three data
calls refuse only a local build
([`read.rs:42`](../src/syscall/microkernel/data/read.rs#L42 "current_is_local_build"),
[`import_read.rs:38`](../src/syscall/microkernel/data/import_read.rs#L38 "current_is_local_build"),
[`stat.rs:27`](../src/syscall/microkernel/data/stat.rs#L27 "current_is_local_build")),
and the only setter of a root sets `local_build` too
([`local_finish.rs:59`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L59 "mark_local_build")).
Response: the tool is not marked `local_build`; the three calls refuse a
rooted caller as well (root page, the data volume).

**T3, minor: build-script directives are a deputy route.** Holds: cargo
reads the output of a build script inside rustc-test (cargo page), and
nothing filtered `cargo::rustc-link-arg` or `rustc-link-search` before
they reached the link. A script may also print a link path of the kind
`dependency`, the spelling cargo uses for its own, and cargo passes link
paths on to dependent units, so the kind and the unit of the script are
no test. Bound: the scripts are fixed pack content, and the routes rule
still bounds the result. Response: the `Executor` refuses link arguments
it did not set, a `-L` other than a deps directory of this build, and a
`-l` with `/`, `..` or `+verbatim` (rustc page).

**T4, minor: the built-in holders of LocalSign had no stated key.** Holds:
the holders are reached through spec names
([`roles.rs:36`](../src/userspace/capsule_linux/roles.rs#L36 "app.linux.install")),
and copies install from recorded caps
([`src/kernel_core/process_spawn/capsule_spawn/admitted_copies/copy_rule.rs:78`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/copy_rule.rs#L78 "admit_copy")).
The role is a `const` and the spec a local built per call
([`role_spawn.rs:48`](../src/userspace/capsule_linux/role_spawn.rs#L48 "CapsuleSpecVerified")),
so no address is an identity. Response: a `LocalSignHolder` token, made
only by the spawn call of each holder and passed beside the spec; a copy
passes none and holds no LocalSign (routes page).

**T5, nit: a tool form with no manifest.** Holds: `manifest_len == 0`
and `trailer_len == 0` fall into the copy branch
([`src/syscall/microkernel/proc_spawn/call.rs:90`](../src/syscall/microkernel/proc_spawn/call.rs#L90 "manifest_len == 0")).
The start rule makes it EPERM today, so it is not reached. Response:
EINVAL in the form word (start page).

## Implementation conditions

Each passes before ADR 0006 is built. Files are under `userland/` unless
named otherwise.

| Cond. | What holds | Test |
|---|---|---|
| 1 (T1) | the gate of a tool tree admits only a sender whose root, as the kernel answers it, lies inside the tree, and the kernel client acting for such a pid, held to the root of that pid; the signed form is refused the names of a tool tree; the tool refuses to start in a run directory that already exists | `fs_proofs/src/vfs_tool_tree_tests.rs`: a pid holding `tool.cc-test` on 5262, unrooted, gets ENOENT for every op under `/tmp/cc`; sender 0 acting for a child of run A gets ENOENT under run B and under `<A>/tool/`; `tool_root_tests.rs`: the names check refuses `tool.cc-test` to the signed form; booted step `run.preplant` of `nonos_llvm/test/cc-test.steps`: a dev-sealed cc-test started by the signed form from the Terminal is EPERM, the next `MkToolRun` registers its endpoint, and a run whose directory exists ends with no `[TOOL-START]` line |
| 2 (T2) | `MkDataRead`, the import read and the data stat refuse a `rooted(pid)` caller; the tool is not marked `local_build` | step `run.routes`: `MkDataRead` from the tool is EPERM; `kernel_proofs/src/process/local_build/start_glue_tests.rs`: the rooted check present in `data/read.rs`, `import_read.rs` and `stat.rs` |
| 3 (T3) | the `Executor` of rustc-test refuses a `-C link-arg` it did not set, a `-L` other than `dependency=` naming exactly a deps directory of this build, and a `-l` whose name holds `/` or `..` or that carries `+verbatim` | `nonos_rustc/test/host.sh`: a build script printing `cargo::rustc-link-arg=-o` with the path of another unit fails the build and the file is not written; so do `rustc-link-search=dependency=` and `native=` with any path, and `rustc-link-lib=static:+verbatim=../x.a` |
| 4 (T4) | LocalSign is installed only with `tool_root` or a `LocalSignHolder`, a kernel type with no public constructor that only the spawn call of each built-in holder makes and passes beside the spec; no spec, name or manifest carries it; a copy holds no LocalSign | `kernel_proofs/src/process/local_build/mask_tests.rs`: a spec with every field of the install role, or the name of the Terminal, passed with no holder loses LocalSign; a copy of a holder loses it; glue: the token is made only at the three spawn calls |
| 5 (T5) | `TOOL_FORM` with `manifest_len == 0` is EINVAL | `kernel_proofs/src/process/local_build/form_word_tests.rs` |
| 6 | every test the start, root, routes, rustc, cargo and third review pages list passes | `form_word_tests`, `tool_form_tests`, `tool_sign.rs`, `test_cc_test_dev_caps.py`, `check_tool_start_caps.py` with its planted entry; steps `run.line`, `run.root`, `run.routes`, `run.plant`, `run.child`, `selftest.mark`; `cap_audit_local_sign.py`, `vfs_tool_tree_tests`, `tool_root_tests`, `start_rule_tests` (Kani), `start_glue_tests`, `mask_tests` (Kani); `test_cc_test_unregistered.py`, the `reverts.py` entry of the C library fake, `ceiling_tests`, `host.sh` and `patches.sh` |

## Residual risks accepted

Consent is per machine; the pack location of rustc-test is set in this
record and reviewed before it is built; the bounds of ADR 0004 apply in
its first release.

## T3 as built: writes and link steering, not reads

A second review of condition 3 found more routes; each is closed before
rustc runs, now in the process of rustc-test
([`cargo_rustc.rs:53`](../userland/nonos_rustc/drive/cargo_rustc.rs#L53 "line")).
The sysroot comes from the `RUSTC` cargo hands the wrapper as argv[1],
never from `RUSTC_TEST_SYSROOT`, which a build script sets with
`cargo::rustc-env` and which is refused, EPERM
([`confine_env.rs:16`](../userland/nonos_rustc/drive/confine_env.rs#L16 "refused")).
So are `RUST_TARGET_PATH`, a planted target spec, and every `LLD_*`,
`LLD_REPRODUCE` a tar of every link input; `RUSTC_ICE`, `LD_*` and
`RUSTC_TEST_*` are removed. A linker, linker flavor or self-contained
link other than the host flags, a feature list and a crate attribute
are refused, and `-Zallow-features=` goes on every command, so
`#![feature(link_arg_attribute)]` fails with E0725
([`confine_flags.rs:107`](../userland/nonos_rustc/drive/confine_flags.rs#L107 "steer")).

T3 confines what the link writes and where it is steered. It does not
confine what a compile reads under the run directory, which no check of
the command can see: `include_bytes!` and `include_str!`, a `#[path]`
module, `.incbin` in `global_asm!`, and a static library a `#[link]`
attribute names, found in a deps directory or the sysroot. The root of
the tool (root page), a later unit, is what bounds those reads.
