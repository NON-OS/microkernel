"""The thread name fixes of reverts.py: prctl routed to thread_name.c
(sys.c) and the name each thread keeps there, as the exact text each
changed."""

SYS = "src/nonos/sys.c"
NAME = "src/nonos/thread_name.c"
KEPT = ("thread_name_kept", "sys_tests")

# name: (test, binary, [(file, fixed text, text before the fix)])
THREAD_NAME = {
    "name-dispatch": (*KEPT, [
        (SYS, "\tcase SYS_prctl:       return __nonos_prctl(a, b);\n",
              "\tcase SYS_prctl:       return -EINVAL;\n"),
    ]),
    "name-per-thread": (*KEPT, [
        (NAME, "static __thread char name[NAME_LEN];\nstatic __thread int named;\n",
               "static char name[NAME_LEN];\nstatic int named;\n"),
    ]),
    "name-set": (*KEPT, [(NAME, "\t\tnamed = 1;\n", "")]),
    "name-cut": (*KEPT, [(NAME, "\t\tto[NAME_LEN - 1] = 0;\n", "")]),
    "name-program": (*KEPT, [
        (NAME, "named ? name : program_invocation_short_name;", "name;"),
    ]),
}
