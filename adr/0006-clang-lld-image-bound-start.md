# ADR 0006: the start a tool makes, held by the kernel

Part of [ADR 0006](0006-clang-lld-image-bound.md), status accepted with
conditions after the third security review. A condition named C-n is a
condition of the first [review](0006-clang-lld-image-bound-review.md), one
named n of the [third review](0006-clang-lld-image-bound-review-3.md), one
named Tn of the [fourth review](0006-clang-lld-image-bound-review-4.md). In
the first release of [ADR 0004](0004-spawn-image-staged-in-frames.md) a start
of a tool keeps the path of today and its bound of 16 MiB.

## The form word (condition 4)

A bit of the reserved word, `TOOL_FORM`
([`form.rs:30`](../src/syscall/microkernel/proc_spawn/form.rs#L30 "TOOL_FORM")),
beside `RELEASE_FORM`. Built, in this order, before the hold
([`call.rs:78`](../src/syscall/microkernel/proc_spawn/call.rs#L78 "hold")):

1. `TOOL_FORM` is masked out of the word the routes are read from
   ([`form.rs:73`](../src/syscall/microkernel/proc_spawn/form.rs#L73 "routes_word")).
2. `TOOL_FORM` with `RELEASE_FORM`, `cert_len != 0`, `trailer_len != 0`,
   `manifest_len == 0` (which would reach the copy branch), `manifest_len`
   past `ROOT_MAX`, the 4096 bytes the local form also reads, or
   `elf_len == 0` is EINVAL, T5
   ([`form.rs:54`](../src/syscall/microkernel/proc_spawn/form.rs#L54 "ROOT_MAX")).
3. A well-formed tool form goes to the start rule, then to step 1 of the
   route ([`tool.rs:44`](../src/syscall/microkernel/proc_spawn/tool.rs#L44 "start")) on a
   development kernel; a release kernel answers EPERM with one line
   ([`refused`](../src/syscall/microkernel/proc_spawn/tool.rs#L83 "refused")).

The manifest field carries the asked root, as on the local form.

## The tool form of `MkProcSpawn` (C-1, conditions 7 and 8)

1. The form word, as above: EINVAL, EPERM. The caller holds ProcessSpawn
   and LocalSign, is rooted, carries the tool mark, and was started by a
   caller through `MkToolRun`, never by the kernel: else EPERM.
2. The limits of the parent and the live children of the tool, at most
   `TOOL_CHILDREN` = 4 ([root](0006-clang-lld-image-bound-root.md)):
   EAGAIN. The asked caps within
   [`LOCAL_CEILING`](../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")
   and the caller: EPERM. The asked root strictly below the child tree
   of the tool root: EINVAL.
3. The image copied and measured by the kernel.
4. The admission, with no tag: the enrolled local root must name
   `Authority::Developer`, the test of the local form
   ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs:58`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L58 "authority_for")),
   else `NotLocalBuild`, EACCES
   ([`src/syscall/microkernel/proc_spawn/errno.rs:51`](../src/syscall/microkernel/proc_spawn/errno.rs#L51 "NotLocalBuild")).
   The caps are those of
   [`local_admit`](../src/security/local_build/rules_admit.rs#L64 "local_admit")
   with the console grants. The measurement is the one the kernel took in
   step 3. No [`sign`](../src/security/local_build/sign.rs#L33 "sign") and
   no `verify`: a tag minted and checked at once with the same key
   ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs:39`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L39 "verify"))
   proves nothing beyond the authority, and a tag would be a lasting
   credential in kernel memory across a yield.
5. The serial line, then the start, recorded `Authority::Developer` as a
   local build.

`MkLocalSign` refuses a rooted caller and any caller of a tool namespace
(routes page), EPERM, before it hashes. A tool can start a program it
built, holds no tag, and none is made for it.

## The registry entry (C-3, condition 6)

The entries of cc-test and rustc-test
([`lang_tests.rs:91`](../src/userspace/tool_capsules/lang_tests.rs#L91 "SANDBOX_CAPS"),
[`lang_tests.rs:102`](../src/userspace/tool_capsules/lang_tests.rs#L102 "SANDBOX_CAPS"))
become `SANDBOX_CAPS | serial_debug_cap() | tool_start_caps()`, where
`tool_start_caps` is LocalSign and ProcessSpawn under
`cfg!(feature = "nonos-dev-attest")` and 0 otherwise, as
[`src/userspace/capsule_terminal/spawn.rs:61`](../src/userspace/capsule_terminal/spawn.rs#L61 "dev_build_caps")
is for the Terminal. The two bits also go in `CAPSULE_DEV_OPTIONAL_CAPS`
of each tool, which grants nothing by itself. `scripts/check_sealed_caps.py`
reads sealed manifests and the catalogue, not the registry, so a new
check, `check_tool_start_caps.py` under `scripts/`, reads
`src/userspace/tool_capsules/*.rs` and fails on any entry that reaches
LocalSign or ProcessSpawn outside a `nonos-dev-attest` gate; it carries a
planted entry as its self-test and runs in release CI. The release
guarantee does not rest on these gates alone: the mask of the routes page
holds with no feature.

## The serial line (C-4)

`[TOOL-START] tool=cc-test pid=T measurement=M caps=C root=R`, the root last, where `M`
is the first 8 bytes of the measurement, as the label of a local build
([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs:85`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L85 "label")),
printed after the admission and before the start.

**Consent** to run what this machine builds is the enrolment of the
local root, once per machine
([`local.rs:34`](../src/security/dev_roots/local.rs#L34 "grant_local_root"),
[`local.rs:73`](../src/security/dev_roots/local.rs#L73 "installed software may run")).
There is no consent per build or per start. A tool started by the person
through `MkToolRun` starts what it built under that consent. A tool the
kernel starts, the boot self-test of `nonos-tool-selftest`
([`src/userspace/tool_capsules/run.rs:115`](../src/userspace/tool_capsules/run.rs#L115 "run_embedded_for_kernel")),
which skips the caller bound
([`src/userspace/tool_capsules/run.rs:74`](../src/userspace/tool_capsules/run.rs#L74 "check")), is
refused the tool form: no local build starts unattended.

## The holders of LocalSign (C-5)

The install role of the Linux personality
([`roles.rs:47`](../src/userspace/capsule_linux/roles.rs#L47 "LocalSign")),
the Terminal on a development kernel
([`src/userspace/capsule_terminal/spawn.rs:63`](../src/userspace/capsule_terminal/spawn.rs#L63 "LocalSign")),
spawn_proof ([`spawn.rs:63`](../src/userspace/capsule_spawn_proof/spawn.rs#L63 "LocalSign")),
each by a holder token (routes page, T4), and cc-test and rustc-test on a
development kernel when started as the registered tool. The comment at
[`mk_trust.rs:48`](../src/syscall/contract/cap_table/mk_trust.rs#L48 "A holder of LocalSign")
becomes: a holder of LocalSign may leave the failed job line of its own
pid here and nothing else; cap_audit lists the holders.

## Tests

| Cond. | New test | What it proves |
|---|---|---|
| 4 | `kernel_proofs/src/process/local_build/form_word_tests.rs` | each combination of `TOOL_FORM` with `RELEASE_FORM`, a certificate or a trailer is EINVAL, and `TOOL_FORM` with `manifest_len == 0` (T5); glue on `mod.rs`: the mask of the routes, then `admits`, before `hold` |
| C-1, 7 | `kernel_proofs/src/process/local_build/tool_form_tests.rs` | glue: the tool form calls neither `sign` nor `verify` nor a copy to user memory; `MkLocalSign` refuses a rooted caller and a tool namespace before it hashes |
| C-1 | `capsule_spawn_proof/src/local_build/tool_sign.rs` | booted: its rooted child and the second thread of that child calling `MkLocalSign` get EPERM or the SIGSYS end (amendment A4) |
| C-3, 6 | `nonos_dev_image_tests/test_cc_test_dev_caps.py`; the new `check_tool_start_caps.py` with its planted entry | the bits only under `nonos-dev-attest`; the check fails on the planted entry |
| C-4, 5 | steps `run.line` and `run.root` of `userland/nonos_llvm/test/cc-test.steps` | the errno each step records, as the routes page states |
| 8 | the step `selftest.mark` | the tool started by the self-test, holding neither bit after the mask: its first call of the tool form or `MkLocalSign` ends it with SIGSYS, status 159 ([`src/syscall/contract/dispatch.rs:62`](../src/syscall/contract/dispatch.rs#L62 "end_if_undeclared")); EPERM is only the handler refusal of a holder of the bit |
| C-5 | `cap_audit_local_sign.py`, beside `scripts/cap_audit.py` | the holders of LocalSign match the list; one more fails it |
