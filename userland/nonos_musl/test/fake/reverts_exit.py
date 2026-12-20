"""The exit fix of reverts.py: a thread asleep in a futex wait ends itself
when another thread exits the program, as the exact text it changed."""

SYS = "src/nonos/sys.c"

# name: (test, binary, [(file, fixed text, text before the fix)])
EXIT_REVERTS = {
    "exit-seen-asleep": ("exit_ends_others", "sys_tests", [
        (SYS, "\t\t__nonos_trap(MK_FUTEX_WAIT, (long)slot, seen, left, 0, 0, 0);\n\t\t__nonos_end_if_exiting();\n",
              "\t\t__nonos_trap(MK_FUTEX_WAIT, (long)slot, seen, left, 0, 0, 0);\n"),
    ]),
}
