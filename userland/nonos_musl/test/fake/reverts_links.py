"""The reverts of symbolic links (src/nonos/links.c and its calls in fd.c),
in the form of reverts.py. Each takes one
behaviour back to what the library did before, or to the plain mistake its
test is there to catch."""

FD = "src/nonos/fd.c"
LINKS = "src/nonos/links.c"

SYMLINKAT = "\tcase SYS_symlinkat: return __nonos_symlinkat((const char *)a, b, (const char *)c);\n"
SYMLINK = "\tcase SYS_symlink: return __nonos_symlinkat((const char *)a, AT_FDCWD, (const char *)b);\n"
READLINK = "\tcase SYS_readlink: return __nonos_readlinkat(AT_FDCWD, (const char *)a, (char *)b, c);\n"
ASK = "\trc = vfs_call(caller(), OP_READLINK, body, 1 + pl, target, sizeof target);\n"
MISS = "\tif (rc == -ENOENT || rc == -EACCES) return not_a_link(path);\n"

LINK_REVERTS = {
    # symlink and symlinkat refused, as before: no SYMLINK is sent.
    "link-symlink-op": ("link_symlink", "tests", [
        (FD, SYMLINKAT, "\tcase SYS_symlinkat: return -EPERM;\n"),
        (FD, SYMLINK, "\tcase SYS_symlink: return -EPERM;\n"),
    ]),
    # The dirfd of symlinkat left out: the name is read from the cwd.
    "link-symlinkat-dirfd": ("link_symlink", "tests", [
        (FD, SYMLINKAT, SYMLINKAT.replace("a, b,", "a, AT_FDCWD,")),
    ]),
    # readlink as before: no READLINK, EINVAL for whatever is there.
    "link-readlink-op": ("link_readlink", "tests", [(LINKS, ASK, "\trc = -ENOENT;\n")]),
    # A NUL put after the target, which Linux never writes.
    "link-readlink-nul": ("link_readlink", "tests", [
        (LINKS, "\tmemcpy(buf, target, rc);\n", "\tmemcpy(buf, target, rc);\n\tif (rc < want) buf[rc] = 0;\n"),
    ]),
    # The target written whole past a buffer too short for it.
    "link-readlink-cut": ("link_readlink_cut", "tests", [(LINKS, "\tif (rc > want) rc = want;\n", "")]),
    # A size of 0 asked of the store, not refused EINVAL first.
    "link-readlink-size": ("link_readlink_cut", "tests", [(LINKS, "\tif (want <= 0) return -EINVAL;\n", "")]),
    # ENOENT of READLINK passed on: "/", a device and file/x are not EINVAL.
    "link-not-a-link": ("link_readlink_einval", "tests", [
        (LINKS, MISS, "\tif (rc == -EACCES) return not_a_link(path);\n"),
    ]),
    # The refusal of READLINK to a rooted process passed on for every path.
    "link-rooted": ("link_rooted", "tests", [(LINKS, MISS, "\tif (rc == -ENOENT) return not_a_link(path);\n")]),
    # Every EACCES read as no link: the link of another reads EINVAL.
    "link-refusal-kept": ("link_foreign", "tests", [
        (LINKS, MISS, "\tif (rc == -EACCES) return -EINVAL;\n\tif (rc == -ENOENT) return not_a_link(path);\n"),
    ]),
    # The dirfd of readlinkat left out.
    "link-readlinkat-dirfd": ("link_readlinkat", "tests", [
        (FD, "\tcase SYS_readlinkat: return __nonos_readlinkat(a,", "\tcase SYS_readlinkat: return __nonos_readlinkat(AT_FDCWD,"),
    ]),
    # The checks of the target before the request taken out.
    "link-empty-target": ("link_refusals", "tests", [(LINKS, "\tif (!*target) return -ENOENT;\n", "")]),
    "link-long-target": ("link_refusals", "tests", [
        (LINKS, "\tif (tl > NONOS_PATH_MAX) return -ENAMETOOLONG;\n", ""),
    ]),
    # link with no case of its own: ENOSYS, not the EPERM of a store with no hard links.
    "link-hard-eperm": ("link_hard", "tests", [(FD, "#ifdef SYS_link\n\tcase SYS_link:\n#endif\n", "")]),
    # readlink as before for the walk of realpath: no link is ever followed.
    "link-readlink-sys": ("link_realpath", "tests", [(FD, READLINK, "\tcase SYS_readlink: return -EINVAL;\n")]),
}
