"""The reverts of dotdot.c and of the lines of fd.c normalise that ask it,
in the form of reverts.py: name -> (test, binary, [(file, fixed, before)]),
with those of list_dir of fd.c, which never asks LIST for a "<dir>/.."."""
from reverts_list import LIST_REVERTS

FD = "src/nonos/fd.c"
DOTDOT = "src/nonos/dotdot.c"

DOTDOT_REVERTS = {
    # ".." dropped the name before it by its text alone.
    "dotdot-lookup": ("dotdot_looked_up", "sys_tests", [
        (FD, "\t\t\tint rc = __nonos_dotdot_dir(buf);\n\t\t\tif (rc) return rc;\n", ""),
    ]),
    # The name went but its slash stayed: "/tmp/d/../f" became "/tmp//f".
    "dotdot-slash": ("dotdot_looked_up", "sys_tests", [
        (FD, "\t\t\twhile (n > 1 && buf[n - 1] != '/') n--;\n\t\t\tif (n > 1) n--;\n",
         "\t\t\tn--;\n\t\t\twhile (n > 1 && buf[n - 1] != '/') n--;\n"),
    ]),
    "dotdot-not-dir": ("dotdot_looked_up", "sys_tests", [
        (DOTDOT, "S_ISDIR(k.st_mode) ? 0 : -ENOTDIR", "0"),
    ]),
    # getcwd gave the name of a working directory removed under it.
    "cwd-removed": ("cwd_removed", "sys_tests", [
        (FD, "\t\tif (rc == -ENOENT || (!rc && !S_ISDIR(k.st_mode))) return -ENOENT;\n", ""),
    ]),
} | LIST_REVERTS
