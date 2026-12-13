"""The statx fixes of reverts.py: the call of fd.c that routes it and the
checks and mask of statx.c, as the exact text each changed."""

FD = "src/nonos/fd.c"
STATX = "src/nonos/statx.c"

# name: (test, binary, [(file, fixed text, text before the fix)])
STATX_FIXES = {
    "statx-dispatch": ("statx_file", "tests", [
        (FD, "\tcase SYS_statx:\n\t\treturn __nonos_statx(a, (const char *)b, c, d, (struct statx *)e);\n", ""),
    ]),
    "statx-unknown-flag": ("statx_refusals", "tests", [
        (STATX, "\tif (flags & ~KNOWN_FLAGS) return -EINVAL;\n", ""),
    ]),
    "statx-both-sync": ("statx_refusals", "tests", [
        (STATX, "\tif ((flags & SYNC_KINDS) == SYNC_KINDS) return -EINVAL;\n", ""),
    ]),
    "statx-reserved-mask": ("statx_refusals", "tests", [
        (STATX, "\tif (mask & STATX__RESERVED) return -EINVAL;\n", ""),
    ]),
    "statx-null-buffer": ("statx_refusals", "tests", [
        (STATX, "\tif (!out) return -EFAULT;\n", ""),
    ]),
    "statx-null-path": ("statx_refusals", "tests", [
        (STATX, "\t\tif (!(flags & AT_EMPTY_PATH)) return -EFAULT;\n", ""),
    ]),
    "statx-times-mask": ("statx_dir_dev", "tests", [
        (STATX, "(S_ISREG(k->st_mode) ? FILE_TIMES : 0)", "FILE_TIMES"),
    ]),
    "statx-rdev": ("statx_dir_dev", "tests", [
        (STATX, "\tx->stx_rdev_major = major(k->st_rdev);\n", ""),
    ]),
    # The change time Zig std requires of a regular file it stats.
    "statx-ctime-mask": ("statx_fresh", "tests", [
        (STATX, "(STATX_ATIME | STATX_MTIME | STATX_CTIME)", "(STATX_ATIME | STATX_MTIME)"),
    ]),
}
