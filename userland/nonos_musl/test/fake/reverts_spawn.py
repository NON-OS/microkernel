"""The posix_spawn fixes of reverts.py (overlay/src/nonos/spawn.c and
spawn_form.c), as the exact text each changed: the streams of a child, the
start blob, and the form MkProcSpawn is asked in, the tool form of a rooted
process among them. tests holds each to its test."""

SPAWN = "src/nonos/spawn.c"
FORM = "src/nonos/spawn_form.c"

# name: (test, binary, [(file, fixed text, text before the fix)])
SPAWN_REVERTS = {
    "spawn-routes": ("spawn_routes", "tests", [
        (FORM, ".args_len = blen, .reserved = *routes };", ".args_len = blen };"),
    ]),
    "spawn-stdin-shared": ("spawn_routes", "tests", [
        (SPAWN, "\t\telse if (!(routes & IN_PARENT))\n", "\t\telse\n"),
    ]),
    "spawn-routes-no-copy": ("spawn_routes", "tests", [
        (SPAWN, "kid_add(pid, routes ? DRAIN_NONE : drain);", "kid_add(pid, drain);"),
    ]),
    "spawn-cap-check": ("spawn_refused", "tests", [
        (SPAWN, "\tif (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_PROCESS_SPAWN, 0, 0, 0, 0) != 1) return EPERM;\n", ""),
    ]),
    "spawn-stdin-pipe": ("spawn_pipes", "tests", [
        (SPAWN, "\t\tif (in && in->kind == K_PIPE_R) __nonos_pipe_to_child(in->pipe, pid);\n\t\telse ",
                "\t\t"),
    ]),
    "spawn-stdout-pipe": ("spawn_pipes", "tests", [
        (SPAWN, "\t\tif (out && out->kind == K_PIPE_W) __nonos_pipe_from_child(out->pipe, pid);\n", ""),
    ]),
    "spawn-blob-end": ("spawn_pipes", "tests", [
        (SPAWN, "\t*len = at - 1;", "\t*len = at;"),
    ]),
    "spawn-file-stream": ("spawn_refused", "tests", [
        (SPAWN, "\tif (in && in->kind != K_STDIN && in->kind != K_TTY && !__nonos_is_dev_null(in) && in->kind != K_PIPE_R) rc = ENOTSUP;\n", ""),
    ]),
    "spawn-copy-out": ("spawn_inherit", "tests", [
        (SPAWN, "{ drain = DRAIN_COPY; routes |= OUT_PARENT; }", "{ drain = DRAIN_NONE; routes |= OUT_PARENT; }"),
    ]),
    # A refused tool form asked again without the routes, which clears the
    # form bit too and asks the copy form.
    "tool-form-resend": ("tool_form_rooted", "tests", [
        (FORM, "== -EINVAL && *routes && !tool) {", "== -EINVAL && *routes) {"),
    ]),
    # The wrong form: the tool form bit left out of the word.
    "tool-form-bit": ("tool_form_rooted", "tests", [
        (FORM, "\t\treq.reserved |= TOOL_FORM;\n", ""),
    ]),
    # The wrong form: a process not rooted asks the tool form.
    "tool-form-rooted": ("tool_form_unrooted", "tests", [
        (FORM, "(r = rooted()) != 0", "(r = 1) != 0"),
    ]),
    # The wrong root: the working directory of the parent, not the child.
    "tool-form-child-root": ("tool_form_rooted", "tests", [
        (SPAWN, "\tlong pid = __nonos_spawn_send(base, m.cwd, &routes, blob, blen);",
                "\tchar here[NONOS_PATH_MAX + 1];\n"
                "\tsys(SYS_getcwd, (long)here, sizeof here, 0, 0);\n"
                "\tlong pid = __nonos_spawn_send(base, here, &routes, blob, blen);"),
    ]),
    # The wrong caps: none asked, not the local ceiling held.
    "tool-form-caps": ("tool_form_rooted", "tests", [
        (FORM, "\t\t\t\treq.requested_caps |= 1ULL << b;\n", "\t\t\t\t;\n"),
    ]),
    # A changed errno: EACCES of the tool form read as the ENOEXEC of a
    # signed program whose files did not verify.
    "tool-form-eacces": ("tool_form_refusals", "tests", [
        (FORM, "if (!rc && !tool && pid == -EACCES)", "if (!rc && pid == -EACCES)"),
    ]),
    # A changed errno: a MkFileRoot error read as not rooted, so ENOENT.
    "tool-form-root-error": ("tool_form_root_error", "tests", [
        (FORM, "\treturn r > 0 ? -EIO : r;", "\treturn 0;"),
    ]),
    # MkFileRoot asked by a process without IPC, a call it may not make.
    "tool-form-ipc": ("tool_form_unrooted", "tests", [
        (FORM, "\tif (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_IPC, 0, 0, 0, 0) != 1) return 0;\n", ""),
    ]),
    # An error answer of MkCapCheck read as IPC held: MkFileRoot asked of
    # a process that may not make it.
    "tool-form-ipc-answer": ("tool_form_odd_answers", "tests", [
        (FORM, "CAP_IPC, 0, 0, 0, 0) != 1) return 0;", "CAP_IPC, 0, 0, 0, 0) == 0) return 0;"),
    ]),
    # A changed errno: a MkFileRoot answer past the empty buffer read as
    # rooted, not EIO.
    "tool-form-root-length": ("tool_form_odd_answers", "tests", [
        (FORM, "\treturn r > 0 ? -EIO : r;", "\treturn r;"),
    ]),
    # The wrong form: a certificate with no image beside it sent as a tool.
    "tool-form-cert-alone": ("tool_form_cert_alone", "tests", [
        (FORM, "rc == ENOENT && !f[1] && ", "rc == ENOENT && "),
    ]),
    # The wrong form: the tool form bit sent without the routes beside it.
    "tool-form-routes": ("tool_form_rooted", "tests", [
        (FORM, "\t\treq.reserved |= TOOL_FORM;\n", "\t\treq.reserved = TOOL_FORM;\n"),
    ]),
    # A changed errno: a certificate that cannot be read sent as a tool.
    "tool-form-cert-unread": ("tool_form_cert_unread", "tests", [
        (FORM, "if (rc == ENOENT && !f[1] && ", "if (rc && !f[1] && "),
    ]),
    # The ceiling asked of a process whose MkFileRoot failed.
    "tool-form-caps-unrooted": ("tool_form_root_error", "tests", [
        (FORM, "b = 0; r > 0 && b < 64;", "b = 0; b < 64;"),
    ]),
    # An error answer of MkCapCheck for a ceiling bit read as held.
    "tool-form-caps-answer": ("tool_form_rooted", "tests", [
        (FORM, "1L << b, 0, 0, 0, 0) == 1)", "1L << b, 0, 0, 0, 0))"),
    ]),
    # The wrong image: a .elf that cannot be read replaced by the file at
    # the path, not only a missing one.
    "tool-form-elf-enoent": ("tool_form_elf_unread", "tests", [
        (FORM, ".elf\", &f[0], &n[0])) == ENOENT) rc", ".elf\", &f[0], &n[0])) != 0) rc"),
    ]),
    # The wrong image: the file at the path read before <base>.elf.
    "tool-form-elf-first": ("tool_form_rooted", "tests", [
        (FORM, "read_all(base, \".elf\", &f[0], &n[0])) == ENOENT) rc = read_all(base, \"\", &f[0], &n[0]);",
               "read_all(base, \"\", &f[0], &n[0])) == ENOENT) rc = read_all(base, \".elf\", &f[0], &n[0]);"),
    ]),
    # The wrong form: the tool form bit sent only beside routes.
    "tool-form-bit-no-routes": ("spawn_form_tool_no_routes", "tests", [
        (FORM, "\t\treq.reserved |= TOOL_FORM;\n", "\t\treq.reserved |= *routes ? TOOL_FORM : 0;\n"),
    ]),
    # A signed form refused EINVAL with no routes asked again unchanged.
    "spawn-resend-no-routes": ("spawn_form_signed_resend", "tests", [
        (FORM, "== -EINVAL && *routes && !tool) {", "== -EINVAL && !tool) {"),
    ]),
}
