"""The reverts of chown.c and of the line of fd.c that reaches it, in the
form of reverts.py: name -> (test, binary, [(file, fixed, before)])."""

FD = "src/nonos/fd.c"
CHOWN = "src/nonos/chown.c"
SAME, REF = "chown_unchanged", "chown_refusals"

CHOWN_REVERTS = {
    # Every chown was EPERM, also one that changes nothing.
    "chown-routed": (SAME, "sys_tests", [
        (FD, "\t\treturn __nonos_chown(n, a, b, c, d, e);\n",
             "\t\treturn -EPERM;      /* there are no owners to change to */\n"),
    ]),
    "chown-other-owner": (REF, "sys_tests", [
        (CHOWN, "\tif (uid != (uid_t)-1 && uid != k.st_uid) return -EPERM;\n", ""),
    ]),
    "chown-other-group": (REF, "sys_tests", [
        (CHOWN, "\tif (gid != (gid_t)-1 && gid != k.st_gid) return -EPERM;\n", ""),
    ]),
    # The ids of fchownat read from the wrong arguments: taken ids refused.
    "chown-fchownat-ids": (SAME, "sys_tests", [
        (CHOWN, "uid = c; gid = d; ", ""),
    ]),
    "chown-unknown-flag": (REF, "sys_tests", [
        (CHOWN, "\t\tif (e & ~KNOWN_FLAGS) return -EINVAL;\n", ""),
    ]),
    "chown-fchown-cwd": (REF, "sys_tests", [
        (CHOWN, "\t\tif (a < 0) return -EBADF;\n", ""),
    ]),
}
