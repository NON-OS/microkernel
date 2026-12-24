# ADR 0006, plan: unit 7, the root of a child, built

Part of the [side child](0006-clang-lld-image-bound-plan-side-child.md)
page, item B: the tests of the tool form in both libraries and of the
child directories of both runners, and the reverts each catches.

## The C library

Fake `tool_form_tests.c`, on the kernel of `tool_form_fake.c`: rooted, no
certificate, one `MkProcSpawn` with bit 9, the chdir path as root and the
local ceiling held as caps, an EINVAL made once; EPERM, EAGAIN and EACCES
each as given; not rooted, no bit and no request; a `MkFileRoot` error
returned, no request; no IPC, no `MkFileRoot`; an error answer of
`MkCapCheck` for IPC is not IPC held; a `MkFileRoot` length is EIO; a
certificate with no image is ENOENT, rooted or not; `<base>.elf` (12
bytes) is read before the file at the path (8), and an empty one keeps
its ENOEXEC. `spawn_form_tests.c`: a signed form refused EINVAL with the
routes is asked once more without them, with no routes it is not asked
again, and EACCES is ENOEXEC; the tool form with no routes keeps bit 9.

`reverts_spawn.py`, each caught: the resend after a refusal, the form bit
dropped, the rooted test dropped, the parent directory as root, the caps
dropped, EACCES as ENOEXEC, a `MkFileRoot` error read as not rooted, the
IPC test dropped, an error of `MkCapCheck` read as IPC, a `MkFileRoot`
length read as rooted, a certificate with no image sent as a tool, a
signed form with no routes asked twice, any `.elf` error read as missing,
the two reads swapped, and the form bit sent only beside routes.

`spawn_root_tests.c`, on the same kernel: `NONOS_FILE_ROOT` in the
environment of the child is the root, absolute or made absolute against
the parent directory, from the environment of the process when none is
given; a name that only starts the same is not it; one that does not
resolve is ENOENT with no request. `reverts_spawn_root.py`, each caught:
the child directory as root whatever the variable names, the longer name
taken, a null environment read as none, and an unresolved root read as
none.

## Rust std

`std_pal_proofs` mounts `program.rs`, `form.rs`, `request.rs`, `calls.rs`,
`local_spawn.rs` and `cwd.rs` at the paths std names them, on the fake
kernel of `fake_kernel.rs`. `start_tests.rs` reads a program from files
and sends it: rooted, the tool form with bit 9, the root, the local
ceiling held and the image alone, `<base>.elf` or else the file at the
path; not rooted, the local form with the tag of `MkLocalSign` or the copy
form; without IPC no `MkFileRoot`; a `MkFileRoot` error is its errno with
no request; each refusal is its errno, in the line of `refusal.rs`, asked
once; a signed program is the signed form, rooted or not; `prog.elf` is
read before `prog`, and a `prog.elf` that is a directory is its error;
an empty image is ENOEXEC and a start blob past 32 bits E2BIG, with no
request.
`form_tests.rs` holds the pure choice, a pid past 32 bits as EIO and the
lengths of the request;
`calls_tests.rs` the call numbers, capability bits and errnos against the
kernel; `program_tests.rs` the program a Command names and the root asked.
Planted, each failed them: the word left out of the request, the form bit
cleared, the caps dropped, the rooted test dropped, `MkFileRoot` never
asked, the IPC bit moved, an ERANGE read as 0, the no-pid test dropped,
the root or the caps of the tool form dropped, the tool flag dropped, the
fallback to the file at the path dropped, any `.elf` error read as
missing, the two reads swapped, the empty image or a length past 32 bits
sent, and the errno of a `MkFileRoot` error, of a refusal, of a pid past
32 bits or of a length changed.

## The runners

`tools/nonos_llvm/test_child.py` builds cc-test with its own steps, the
driver faked, and `tools/nonos_rustc/test_steps_child.py` rustc-test with
its own steps.rs and run.rs: each run step runs in its own
`<run>/child/<k>`, seeing `out/` and the files it names alone, both starts
of a step in one child; a child directory already there, or a named file
the tool does not hold, fails the step. Planted, each failed them: the
chdir or `current_dir` dropped, the image by a relative path, the copy
dropped, a child directory reused, `out/` not made, the files a step names
not read, the wrong index, and the second start elsewhere.
