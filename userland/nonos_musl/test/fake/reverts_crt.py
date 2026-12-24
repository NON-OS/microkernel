"""The start code fixes of reverts.py (overlay/crt): the argument blob, the
auxiliary vector and the start rule of a rooted process, as the exact text
each changed. crt_tests holds each to its test."""

CRT = "crt/crt1.c"
CRT_ARGS = "crt/start_args.h"
CRT_HWCAP = "crt/start_hwcap.h"
CRT_ROOT = "crt/start_root.h"

# name: (test, binary, [(file, fixed text, text before the fix)])
CRT_REVERTS = {
    "c1": ("c1_args_grew", "crt_tests", [
        (CRT_ARGS, "\tif (n < 0 || n > cap - 1) n = 0;", "\tif (n < 0) n = 0;"),
    ]),
    "c2": ("c2_full_argv", "crt_tests", [
        (CRT_ARGS, "\tif (need > ARGS_INLINE - 1) {", "\tif (need > ARGS_INLINE) {"),
        (CRT_ARGS, "(long)buf, cap - 1,", "(long)buf, cap,"),
        (CRT_ARGS, "\tif (n < 0 || n > cap - 1) n = 0;", "\tif (n < 0) n = 0;"),
        (CRT_ARGS, "\tbuf[n] = 0;\n", ""),
    ]),
    "c3": ("c3_many_args", "crt_tests", [
        (CRT, "#define MAX_SLOTS 1025", "#define MAX_SLOTS 1024"),
    ]),
    # Pages without the byte for the NUL: a blob of whole pages reads as none.
    "c10-room": ("c10_full_blob", "crt_tests", [
        (CRT_ARGS, "\t\tlong size = (need + 1 + 4095) & ~4095L;", "\t\tlong size = (need + 4095) & ~4095L;"),
    ]),
    "c4": ("c4_program_headers", "crt_tests", [
        (CRT, "\tif (&__ehdr_start) {", "\tif (0) {"),
    ]),
    "c5": ("c5_hwcap", "crt_tests", [
        (CRT, "\t*p++ = AT_HWCAP;  *p++ = (long)hwcap;\n", ""),
    ]),
    "c5-digits": ("c5_hwcap", "crt_tests", [
        (CRT_HWCAP, "\t\tif (d < 0) return;\n", ""),
    ]),
    # The root a rooted process gets never taken: it starts in /.
    "start-root-taken": ("c6_rooted_start", "crt_tests", [
        (CRT_ROOT, "\tmemcpy(__nonos_start_cwd, root, n + 1);\n", ""),
    ]),
    # An answer past the buffer, or a root that is not absolute, taken.
    "start-root-bounds": ("c9_root_failure", "crt_tests", [
        (CRT_ROOT, "\tif (n <= 0 || n > (long)sizeof root - 1 || root[0] != '/') return;",
                   "\tif (n <= 0) return;"),
    ]),
    # MkFileRoot asked by a process without IPC, a call it may not make.
    "start-root-ipc": ("c8_no_ipc_no_ask", "crt_tests", [
        (CRT_ROOT, "\tif (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_IPC, 0, 0, 0, 0) != 1) return;\n", ""),
    ]),
    # The root asked for and taken over a cwd= the header names.
    "start-root-cwd-wins": ("c7_cwd_wins", "crt_tests", [
        (CRT, "\tif (!named_cwd) start_root();", "\tstart_root();"),
    ]),
}
