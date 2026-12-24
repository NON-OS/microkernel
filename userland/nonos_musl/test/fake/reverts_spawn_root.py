"""The root posix_spawn asks a tool form child at (overlay/src/nonos/spawn.c
and spawn_root.c), as the exact text each changed: NONOS_FILE_ROOT of the
child, else its working directory. tests holds each to its test."""

SPAWN = "src/nonos/spawn.c"
ROOT = "src/nonos/spawn_root.c"

# name: (test, binary, [(file, fixed text, text before the fix)])
SPAWN_ROOT = {
    # The wrong root: the working directory of the parent, not the child.
    "tool-form-child-root": ("tool_form_rooted", "tests", [
        (SPAWN, "\tlong pid = __nonos_spawn_send(base, root, &routes, blob, blen);",
                "\tchar here[NONOS_PATH_MAX + 1];\n"
                "\tsys(SYS_getcwd, (long)here, sizeof here, 0, 0);\n"
                "\tlong pid = __nonos_spawn_send(base, here, &routes, blob, blen);"),
    ]),
    # The wrong root: the working directory of the child whatever
    # NONOS_FILE_ROOT names, so a build script cannot reach its OUT_DIR.
    "tool-form-file-root": ("spawn_root_named", "tests", [
        (SPAWN, "\tlong pid = __nonos_spawn_send(base, root, &routes, blob, blen);",
                "\tlong pid = __nonos_spawn_send(base, m.cwd, &routes, blob, blen);"),
    ]),
    # The wrong root: a variable whose name only starts NONOS_FILE_ROOT.
    "tool-form-file-root-name": ("spawn_root_named", "tests", [
        (ROOT, "FILE_ROOT_VAR, sizeof FILE_ROOT_VAR - 1)) continue;",
               "FILE_ROOT_VAR, sizeof FILE_ROOT_VAR - 2)) continue;"),
    ]),
    # The wrong root: a null envp read as no environment, not this one.
    "tool-form-file-root-environ": ("spawn_root_environ", "tests", [
        (ROOT, "*e = envp ? envp : __environ;", "*e = envp;"),
    ]),
    # A changed answer: a root that does not resolve read as none, so the
    # child is asked at its working directory instead.
    "tool-form-file-root-unresolved": ("spawn_root_unresolved", "tests", [
        (ROOT, "\t\treturn rc ? -rc : 0;\n", "\t\tif (!rc) return 0;\n"),
    ]),
}
