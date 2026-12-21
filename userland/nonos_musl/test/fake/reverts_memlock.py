"""The reverts of memlock.c (the memory locks and the memory policy calls)
and of the size sysinfo.c writes, in the form of reverts.py:
name -> (test, binary, [(file, fixed, before)])."""

MEM = "src/nonos/memlock.c"
POLICY = ("\tcase SYS_get_mempolicy:\n\tcase SYS_set_mempolicy:\n\tcase SYS_mbind:\n"
          "\tcase SYS_migrate_pages:\n\tcase SYS_move_pages:\n\t\treturn -ENOSYS;\n")

MEMLOCK = {
    "mlock-range": ("memlock_cases", "tests", [
        (MEM, "\tif (whole < span || start + whole < start) return -EINVAL;\n", ""),
    ]),
    "mlock2-flags": ("memlock_cases", "tests", [
        (MEM, "c & ~MLOCK_ONFAULT ? -EINVAL : ", ""),
    ]),
    "mlockall-flags": ("memlock_cases", "tests", [
        (MEM, "\tif (!flags || (flags & ~(MCL_CURRENT | MCL_FUTURE | MCL_ONFAULT)) || flags == MCL_ONFAULT)\n"
              "\t\treturn -EINVAL;\n", ""),
    ]),
    # The memory policy calls were left to the end of dispatch, with no case
    # that says they are answered as a kernel without NUMA answers them.
    "mempolicy-answered": ("mempolicy_cases", "tests", [(MEM, POLICY, "")]),
    "sysinfo-kernel-layout": ("sysinfo_kernel_layout", "tests", [
        ("src/nonos/sysinfo.c", "\tmemset(si, 0, KERNEL_SYSINFO_SIZE);\n", "\tmemset(si, 0, sizeof *si);\n"),
    ]),
}
