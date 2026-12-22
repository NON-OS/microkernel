"""The reverts of ppid.c (getppid) and of the line of sys.c that reaches
it, in the form of reverts.py: name -> (test, binary, [(file, fixed, before)])."""

SYS = "src/nonos/sys.c"
PPID = "src/nonos/ppid.c"
NAMED, STARTED, ZERO, REF = "ppid_named", "ppid_after_start", "ppid_zero_parent", "ppid_refusals"

PPID_REVERTS = {
    # getppid answered 0 for every process.
    "ppid-routed": (NAMED, "sys_tests", [
        (SYS, "case SYS_getppid:     return __nonos_getppid();",
              "case SYS_getppid:     return 0;    /* no call names the parent */"),
    ]),
    "ppid-own-row": (NAMED, "sys_tests", [(PPID, "if (word(row) == __nonos_pid) return row;", "return row;")]),
    "ppid-offset": (NAMED, "sys_tests", [(PPID, "ROW_PPID = 64,", "ROW_PPID = 72,")]),
    "ppid-unmapped": (NAMED, "sys_tests", [(PPID, "\t\t__nonos_trap(MK_MUNMAP, buf, (long)len, 0, 0, 0, 0);\n", "")]),
    "ppid-asked-again": (STARTED, "sys_tests", [(PPID, "if (row || got < rows) return ppid;", "return ppid;")]),
    "ppid-row-answers": (ZERO, "sys_tests", [(PPID, "if (row || got < rows)", "if (ppid || got < rows)")]),
    "ppid-spare": (ZERO, "sys_tests", [(PPID, "SPARE_ROWS = 8,", "SPARE_ROWS = 0,")]),
    "ppid-count-bound": (REF, "sys_tests", [(PPID, "shown <= 0 || shown > MAX_ROWS", "shown <= 0")]),
    "ppid-count-none": (REF, "sys_tests", [(PPID, "shown <= 0 || shown", "shown < 0 || shown")]),
    "ppid-map-refused": (REF, "sys_tests", [(PPID, "\t\tif (buf < 0 && buf > -4096) return 0;\n", "")]),
}
