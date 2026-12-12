"""The O_PATH fixes of reverts.py: the open of fd.c that serves it, as the
exact text each changed."""

FD = "src/nonos/fd.c"
SERVED = ("\t/* O_PATH keeps only O_DIRECTORY, O_NOFOLLOW and O_CLOEXEC, as Linux does; served as a read-only open. */\n"
          "\tif (flags & O_PATH) acc = O_RDONLY, flags = O_RDONLY | (flags & (O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC));\n")
KEPT = "flags = O_RDONLY | (flags & (O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC));"

# name: (test, binary, [(file, fixed text, text before the fix)])
OPATH = {
    "opath-open": ("opath_tmpdir", "tests", [(FD, SERVED, "\tif (flags & O_PATH) return -EINVAL;\n")]),
    "opath-flags-kept": ("opath_flags", "tests", [(FD, KEPT, "flags &= ~O_PATH;")]),
    "opath-access-mode": ("opath_flags", "tests", [(FD, "acc = O_RDONLY, flags = O_RDONLY", "flags = O_RDONLY")]),
}
