# ADR 0006: the start a tool makes, held by the kernel

Part of [ADR 0006](0006-clang-lld-image-bound.md), status proposed,
revised after security review, for a second review. A condition number
names a condition of the [review](0006-clang-lld-image-bound-review.md).
The image of every start below is staged as
[ADR 0004](0004-spawn-image-staged-in-frames.md) decides.

## The tool form of `MkProcSpawn` (condition 1)

A new bit of the reserved word, `TOOL_FORM`, beside `RELEASE_FORM`
([`mod.rs:56`](../src/syscall/microkernel/proc_spawn/mod.rs#L56 "RELEASE_FORM")),
with no certificate and no trailer; the manifest field carries the file
root, as on the local form. In order:

1. The caller holds ProcessSpawn (the table) and LocalSign, and is rooted
   and carries the tool mark (`start_rule::admits`,
   [routes](0006-clang-lld-image-bound-routes.md)): else EPERM, `[CAP-DENY]`.
2. The limits of the parent: EAGAIN. The asked caps within
   [`LOCAL_CEILING`](../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")
   and the caller: EPERM. The asked root narrowed inside the root of the
   tool: EINVAL.
3. The image staged and measured (ADR 0004).
4. The tag made in kernel memory with
   [`sign`](../src/security/local_build/sign.rs#L41 "ScarceCapability"),
   which refuses a bit beyond the ceiling, and proved at once by the path
   of the local form, which asks for the enrolled local root
   ([`local_proof.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L38 "Developer")):
   not enrolled is `NotLocalBuild`, EACCES
   ([`errno.rs:43`](../src/syscall/microkernel/proc_spawn/errno.rs#L43 "NotLocalBuild")).
   The tag is zeroed and dropped; nothing is copied to user memory.
5. The serial line of condition 4, then the caps admitted by
   [`local_admit`](../src/security/local_build/rules_admit.rs#L64 "local_admit")
   with the console grants, and the start.

`MkLocalSign` gains one check before it hashes: a rooted caller, which a
tool and each of its threads is, is refused EPERM, with a `[CAP-DENY]`
line. Where the tool mark is written, how a thread carries it and how
every other start route answers a tool are on the routes page. A tool can
start a program it built and never holds a tag.

## The file root of a tool (condition 2)

Today a tool starts through `spawn_verified`
([`spec.rs:108`](../src/userspace/tool_capsules/spec.rs#L108 "spawn_verified")),
never through the local form, so its root is the whole store
([`local_build.rs:43`](../src/process/core/local_build.rs#L43 "file_root"))
and a child of it may ask for any root, `/` included
([`rules_path.rs:71`](../src/security/local_build/rules_path.rs#L71 "asked")).

Revised: an entry of the tool registry may name a root, `/tmp/cc` for
cc-test and `/tmp/rustc` for rustc-test, the directories each already
writes. At `MkToolRun`
([`tool_run.rs:70`](../src/syscall/microkernel/tool_run.rs#L70 "run_named"))
and at the self-test start the kernel narrows that root by the root of
the caller with
[`narrow_root`](../src/security/local_build/rules_path.rs#L68 "narrow_root"),
refuses EINVAL when it falls outside, and has install write it with the
tool mark before the pid is queued; not `mark_local_build`, which would
put the tool on the peer list of local builds. The root is fixed per tool,
so no typed path moves it.

A child then asks for a root inside `/tmp/cc`
([`local_child.rs:79`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L79 "narrow_root")):
`/` and `/tmp/cc/../` (which is `/tmp`) are `LoadError::FileRoot`, EINVAL
([`errno.rs:31`](../src/syscall/microkernel/proc_spawn/errno.rs#L31 "FileRoot")).

## The registry entry (condition 3)

The entries of cc-test and rustc-test
([`lang_tests.rs:93`](../src/userspace/tool_capsules/lang_tests.rs#L93 "SANDBOX_CAPS"),
[`lang_tests.rs:104`](../src/userspace/tool_capsules/lang_tests.rs#L104 "SANDBOX_CAPS"))
become `SANDBOX_CAPS | serial_debug_cap() | tool_start_caps()`, where
`tool_start_caps` is LocalSign and ProcessSpawn under
`cfg!(feature = "nonos-dev-attest")` and 0 otherwise, as
[`dev_build_caps`](../src/userspace/capsule_terminal/spawn.rs#L60 "dev_build_caps")
is for the Terminal. The two bits also go in `CAPSULE_DEV_OPTIONAL_CAPS`
of each tool, as for the Terminal
([`Capsule.mk:33`](../userland/capsule_terminal/Capsule.mk#L33 "CAPSULE_DEV_OPTIONAL_CAPS")),
which changes only the sealed manifest and grants nothing by itself. The
entry is already built only with `nonos-dev-attest`
([`lang_tests.rs:85`](../src/userspace/tool_capsules/lang_tests.rs#L85 "nonos-dev-attest"));
the constant keeps the bits out even if that cfg changes.

## The serial line (condition 4)

`[TOOL-START] tool=cc-test pid=T measurement=M root=R caps=C`, where `M`
is the first 8 bytes of the measurement, as the label of a local build
([`local_proof.rs:60`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L60 "label")),
printed after the proof and before the start. A reader of the log can
tell a tool start from `nonos dev run`, which prints no such line, and a
tool starts nothing by any other route (routes page).

**Consent** to run what this machine builds is the enrolment of the
local root, once per machine
([`local.rs:34`](../src/security/dev_roots/local.rs#L34 "grant_local_root"),
with the line at [`local.rs:73`](../src/security/dev_roots/local.rs#L73 "installed software may run")),
restored on later boots. There is no consent per build or per start, for
the Terminal or a tool: starting cc-test is the act of the user, and
without the enrolment a tool starts nothing.

## The holders of LocalSign (condition 5)

Today: the install role of the Linux personality
([`roles.rs:47`](../src/userspace/capsule_linux/roles.rs#L47 "LocalSign")),
the Terminal on a development kernel
([`spawn.rs:62`](../src/userspace/capsule_terminal/spawn.rs#L62 "LocalSign")),
spawn_proof ([`spawn.rs:60`](../src/userspace/capsule_spawn_proof/spawn.rs#L60 "LocalSign")),
and, by this record, cc-test and rustc-test on a development kernel. The
comment at [`mk_trust.rs:52`](../src/syscall/contract/cap_table/mk_trust.rs#L52 "alone holds LocalSign"),
false already, becomes: a holder of LocalSign may leave the failed job
line of its own pid here and nothing else; cap_audit lists the holders.

## Tests

| Cond. | New test | What it proves |
|---|---|---|
| 1 | `kernel_proofs/src/process/local_build/tool_form_tests.rs` | glue: the tool form copies nothing to user memory; `MkLocalSign` refuses a rooted caller before it hashes |
| 1 | `capsule_spawn_proof/src/local_build/tool_sign.rs` | booted: a tool pid calling `MkLocalSign` gets EPERM; `/tmp/cc` holds no trailer after a cc-test run |
| 2 | `kernel_proofs/src/process/local_build/tool_root_tests.rs` | the tool root narrowed by the caller; `/` and `/tmp/cc/../` refused `FileRoot` |
| 2 | a step `run.root` in `userland/nonos_llvm/test/cc-test.steps` | booted: a child asked at `/` fails EINVAL; a child at `/tmp/cc` cannot open a path outside it |
| 3 | `nonos_dev_image_tests/test_cc_test_dev_caps.py` | the entries of cc-test and rustc-test hold bits 33 and 44 only under `nonos-dev-attest` |
| 3 | a planted entry for `scripts/check_sealed_caps.py` | the release catalogue check fails on a tool entry with bit 33 or 44 |
| 4 | a step `run.line` in the steps file | the `[TOOL-START]` line for each start; with the local root not enrolled, EACCES recorded |
| 5 | `cap_audit_local_sign.py`, beside `scripts/cap_audit.py` | the holders of LocalSign match the registry and the list; one more holder fails it |
