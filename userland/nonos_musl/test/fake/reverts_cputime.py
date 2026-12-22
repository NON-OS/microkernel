"""The reverts of cputime.c (the CPU clocks, getrusage and times), of
prio.c (getpriority and setpriority, routed beside them) and of the lines
of sys.c that reach them, in the form of reverts.py:
name -> (test, binary, [(file, fixed, before)]), with those of the
interval timer (reverts_itimer.py), of getppid (reverts_ppid.py) and of
__map_file and the pack of zones (reverts_zone.py) merged in."""

from reverts_itimer import ITIMER
from reverts_ppid import PPID_REVERTS
from reverts_zone import ZONE_REVERTS

SYS = "src/nonos/sys.c"
PID_ID, TID_ID = "src/time/clock_getcpuclockid.c", "src/thread/pthread_getcpuclockid.c"
CPU, PRIO = "src/nonos/cputime.c", "src/nonos/prio.c"
ADV, UNITS, REF, IDS = "cpu_time_advances", "cpu_time_units", "cpu_time_refusals", "cpu_clock_ids"
MADE = "cpu_clock_id_made"

CPU_TIME = {
    # Every clock but the wall and monotonic ones was refused.
    "cpu-clock-routed": (ADV, "sys_tests", [
        (SYS, "\t\treturn __nonos_cpu_clock(clk, ts);\n",
              "\t\t/* No per-process or per-thread CPU time is kept. */\n\t\treturn -EINVAL;\n"),
    ]),
    "cpu-clock-resolution": (ADV, "sys_tests", [
        (CPU, "clk < 0 || clk == CLOCK_PROCESS_CPUTIME_ID || clk == CLOCK_THREAD_CPUTIME_ID ? 1 : 1000000;", "1000000;"),
    ]),
    # getrusage answered zeros whatever ran, and times was ENOSYS.
    "cpu-rusage-routed": (ADV, "sys_tests", [
        (SYS, "\tcase SYS_getrusage:   return __nonos_getrusage(a, (void *)b);\n",
              "\tcase SYS_getrusage:   memset((void *)b, 0, sizeof(struct rusage)); return 0;\n"),
    ]),
    "cpu-times-routed": (ADV, "sys_tests", [(SYS, "\tcase SYS_times:       return __nonos_times((void *)a);\n", "")]),
    "cpu-thread-clock": (ADV, "sys_tests", [
        (CPU, "case CLOCK_THREAD_CPUTIME_ID:  which = CPU_TIME_THREAD;",
              "case CLOCK_THREAD_CPUTIME_ID:  which = CPU_TIME_PROCESS;"),
    ]),
    "cpu-thread-rusage": (ADV, "sys_tests", [
        (CPU, "case RUSAGE_THREAD:   which = CPU_TIME_THREAD;", "case RUSAGE_THREAD:   which = CPU_TIME_PROCESS;"),
    ]),
    "cpu-rusage-usec": (UNITS, "sys_tests", [(CPU, "ns % NS_PER_S / 1000;", "ns % NS_PER_S;")]),
    "cpu-times-ticks": (UNITS, "sys_tests", [
        (CPU, "t->tms_utime = ns / (NS_PER_S / TICKS_PER_S);", "t->tms_utime = ns;"),
    ]),
    "cpu-rusage-who": (REF, "sys_tests", [(CPU, "\tcase RUSAGE_CHILDREN: which = -1; break;\n\tdefault: return -EINVAL;",
                                           "\tcase RUSAGE_CHILDREN: which = -1; break;\n\tdefault: which = -1;")]),
    "cpu-rusage-null": (REF, "sys_tests", [(CPU, "\tif (!ru) return -EFAULT;\n", "")]),
    "cpu-clock-refusal": (REF, "sys_tests", [
        (CPU, "\tif (ns < 0) return ns;\n\tts->tv_sec", "\tts->tv_sec"),
    ]),
    "cpu-rusage-refusal": (REF, "sys_tests", [
        (CPU, "\tif (ns < 0) return ns;\n\tmemset(ru,", "\tmemset(ru,"),
    ]),
    "cpu-times-refusal": (REF, "sys_tests", [
        (CPU, "\t\tif (ns < 0) return ns;\n\t\tmemset(t,", "\t\tmemset(t,"),
    ]),
    # The clocks clock_getcpuclockid and pthread_getcpuclockid make.
    "cpu-id-routed": (IDS, "sys_tests", [
        (CPU, "default: which = of_id(clk); if (which < 0) return which;", "default: return -EINVAL;"),
    ]),
    "cpu-id-own-pid": (IDS, "sys_tests", [(CPU, "!id || id == __nonos_pid ? CPU_TIME_PROCESS : -EINVAL", "CPU_TIME_PROCESS")]),
    "cpu-id-pid-zero": (IDS, "sys_tests", [(CPU, "!id || id == __nonos_pid ?", "id == __nonos_pid ?")]),
    "cpu-id-own-tid": (IDS, "sys_tests", [(CPU, "id == tid ? CPU_TIME_THREAD : -EINVAL", "CPU_TIME_THREAD")]),
    "cpu-id-thread": (IDS, "sys_tests", [(CPU, "if (!(clk & 4)) return", "if (1) return")]),
    "cpu-id-sched": (IDS, "sys_tests", [(CPU, "(clk & 3) != 2", "0")]),
    "cpu-id-resolution": (IDS, "sys_tests", [(CPU, "return clk < 0 || clk ==", "return clk ==")]),
    "cpu-id-positive": (IDS, "sys_tests", [(CPU, "if (clk >= 0 || (clk & 3) != 2)", "if ((clk & 3) != 2)")]),
    # The ids were made for any pid or thread, so a pid 2^29 apart named the caller.
    "cpu-pid-id-other": (MADE, "sys_tests", [(PID_ID, "\tif (pid && (unsigned long)pid != __nonos_pid) return ESRCH;\n", "")]),
    "cpu-pid-id-zero": (MADE, "sys_tests", [(PID_ID, "if (pid && (unsigned long)pid", "if ((unsigned long)pid")]),
    # getpriority and setpriority were ENOSYS.
    "prio-routed": ("priority_fixed", "sys_tests", [
        (SYS, "\t__nonos_prio_syscall,\n", ""),
    ]),
    "prio-get": ("priority_fixed", "sys_tests", [(PRIO, "if (!set) return 20;", "if (!set) return 0;")]),
    "prio-who": ("priority_fixed", "sys_tests", [(PRIO, "\tif (who && (unsigned)who != self) return -ESRCH;\n", "")]),
    "prio-user": ("priority_fixed", "sys_tests", [(PRIO, "self = 1000;", "self = __nonos_pid;")]),
    "prio-which": ("priority_fixed", "sys_tests", [(PRIO, "default: return -EINVAL;", "default: self = __nonos_pid;")]),
    "prio-raise": ("priority_fixed", "sys_tests", [(PRIO, "prio < 0 ? -EACCES : prio", "prio")]),
    "prio-lower": ("priority_fixed", "sys_tests", [(PRIO, " : prio > 0 ? -EPERM : 0;", " : 0;")]),
    # chroot was ENOSYS.
    "chroot-refused": ("chroot_refused", "sys_tests", [(SYS, " case SYS_setfsgid: case SYS_chroot:\n", " case SYS_setfsgid:\n")]),
    "cpu-tid-id-other": (MADE, "sys_tests", [(TID_ID, "\tif (!pthread_equal(t, pthread_self())) return ESRCH;\n", "")]),
}
CPU_TIME |= ITIMER | PPID_REVERTS | ZONE_REVERTS
