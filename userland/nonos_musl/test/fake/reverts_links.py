"""The reverts of symbolic links (src/nonos/links.c, link_stat.c and their
calls in fd.c and statx.c), in the form of reverts.py. Each takes one
behaviour back to what the library did before, or to the plain mistake its
test is there to catch."""

from reverts_hard_link import HARD_LINK_REVERTS
from reverts_list_links import LIST_LINK_REVERTS
from reverts_move_links import MOVE_LINK_REVERTS
from reverts_unlink_links import UNLINK_LINK_REVERTS

FD = "src/nonos/fd.c"
STATX = "src/nonos/statx.c"
LINKS = "src/nonos/links.c"
LSTAT = "src/nonos/link_stat.c"

SYMLINKAT = "\tcase SYS_symlinkat: return __nonos_symlinkat((const char *)a, b, (const char *)c);\n"
SYMLINK = "\tcase SYS_symlink: return __nonos_symlinkat((const char *)a, AT_FDCWD, (const char *)b);\n"
READLINK = "\tcase SYS_readlink: return __nonos_readlinkat(AT_FDCWD, (const char *)a, (char *)b, c);\n"
ASK = "\trc = vfs_call(caller(), OP_READLINK, body, 1 + pl, target, sizeof target);\n"
MISS = "\tif (rc == -ENOENT || rc == -EACCES) return not_a_link(path, rc);\n"
NOTE = ("\t__nonos_links_note();\n"
        "\trc = vfs_call(caller(), OP_SYMLINK, body, 2 + pl + tl, 0, 0);\n"
        "\treturn rc < 0 ? rc : 0;\n")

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
        (LINKS, MISS, "\tif (rc == -EACCES) return not_a_link(path, rc);\n"),
    ]),
    # The refusal of READLINK to a rooted process passed on for every path.
    "link-rooted": ("link_rooted", "tests", [(LINKS, MISS, "\tif (rc == -ENOENT) return not_a_link(path, rc);\n")]),
    # Every EACCES read as no link: the link of another reads EINVAL.
    "link-refusal-kept": ("link_foreign", "tests", [
        (LINKS, MISS, "\tif (rc == -EACCES) return -EINVAL;\n\tif (rc == -ENOENT) return not_a_link(path, rc);\n"),
    ]),
    # A rooted readlink of an own link answered by a stat that follows it:
    # the link reads as the folder it names, EINVAL.
    "link-rooted-own": ("link_rooted", "tests", [
        (LINKS, "\treturn S_ISLNK(k.st_mode) ? refused : -EINVAL;\n", "\treturn -EINVAL;\n"),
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
    "link-hard-eperm": ("link_hard", "tests", [
        (FD, "\tcase SYS_link: return __nonos_linkat(AT_FDCWD, (const char *)a, AT_FDCWD, (const char *)b, 0);\n", ""),
    ]),
    # lstat, fstatat and statx with AT_SYMLINK_NOFOLLOW following the link.
    "link-lstat": ("link_lstat", "tests", [
        (FD, "\tif ((flags & AT_SYMLINK_NOFOLLOW) && !__nonos_lstat_link(path, k)) return 0;\n", ""),
    ]),
    "link-lstat-sys": ("link_lstat", "tests", [(FD, "n == SYS_lstat ? AT_SYMLINK_NOFOLLOW : 0", "0")]),
    "link-statx": ("link_lstat", "tests", [
        (STATX, "flags & (AT_EMPTY_PATH | AT_SYMLINK_NOFOLLOW)", "flags & AT_EMPTY_PATH"),
    ]),
    # The STAT of lstat sent without NOFOLLOW, or the header with no flags.
    "link-nofollow-flag": ("link_lstat", "tests", [(LSTAT, "OP_STAT | VFS_REQ_NOFOLLOW", "OP_STAT")]),
    "link-header-flags": ("link_lstat", "tests", [
        (FD, "\tmemcpy(tx + 8, (uint16_t[]){ op >> 16 }, 2);\n", "\tmemcpy(tx + 8, &zero16, 2);\n"),
    ]),
    # A NOFOLLOW STAT asked by a process that has made no link.
    "link-lstat-unmade": ("link_lstat_none", "tests", [(LSTAT, "\tif (!__nonos_links_made()) return 1;\n", "")]),
    # A link noted only once its SYMLINK is answered: a lost reply hides it.
    "link-note-first": ("link_lost_reply", "tests", [
        (LINKS, NOTE, "\trc = vfs_call(caller(), OP_SYMLINK, body, 2 + pl + tl, 0, 0);\n"
                      "\tif (rc < 0) return rc;\n\t__nonos_links_note();\n\treturn 0;\n"),
    ]),
    # readlink as before for the walk of realpath: no link is ever followed.
    "link-readlink-sys": ("link_realpath", "tests", [(FD, READLINK, "\tcase SYS_readlink: return -EINVAL;\n")]),
}
LINK_REVERTS |= LIST_LINK_REVERTS | UNLINK_LINK_REVERTS | MOVE_LINK_REVERTS | HARD_LINK_REVERTS
