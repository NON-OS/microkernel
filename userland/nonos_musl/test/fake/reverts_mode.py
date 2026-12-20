"""The mode fixes of reverts.py: what chmod keeps (fd.c) and the mode stat
gives back for a directory, as the exact text each changed."""

FD = "src/nonos/fd.c"
DIR = ("chmod_dir_mode", "tests")
OLD_STORE = " ||\n\t\t\t    (!has_mode && !(file && (m == 0644 || m == 0444)))) return -EPERM;"

# name: (test, binary, [(file, fixed text, text before the fix)])
MODE_REVERTS = {
    "chmod-exec-metadata": ("chmod_exec_metadata", "tests", [(FD, OLD_STORE, ") return -EPERM;")]),
    "chmod-old-store-dir": (*DIR, [(FD, OLD_STORE, ") return -EPERM;")]),
    "chmod-dir": (*DIR, [(FD, "dir = S_ISDIR(k.st_mode), owner = dir ? 0700 : 0400;", "dir = 0, owner = 0400;")]),
    "chmod-dir-owner": (*DIR, [(FD, "(m & owner) != owner ||", "0 ||")]),
    "chmod-file-owner": ("chmod_write_bit", "tests", [(FD, "(m & owner) != owner ||", "0 ||")]),
    "chmod-set-id": (*DIR, [(FD, "(m & 07000) || ", "")]),
    "stat-dir-mode": (*DIR, [(FD, "(S_IFDIR | (v->has_mode ? v->mode : 0755))", "(S_IFDIR | 0755)")]),
}
