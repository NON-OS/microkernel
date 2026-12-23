"""The reverts of rename, O_NOFOLLOW and utimensat at a link (do_rename,
do_open and do_utimens in src/nonos/fd.c), in the form of reverts.py:
each takes back one rule, that these calls meet the link itself and are
not sent on to what it names."""

FD = "src/nonos/fd.c"

OLD = "\tif (__nonos_is_link(a) ? (va.flags = 0) : (rc = vfs_stat(a, &va))) goto out;\n"
NEW = "\trc = __nonos_is_link(b) ? (vb.flags = 0) : vfs_stat(b, &vb);\n"
LOOP = "\tif ((flags & O_NOFOLLOW) && __nonos_is_link(path)) return -ELOOP;\n"

MOVE_LINK_REVERTS = {
    # rename stat the old name through the link: a dangling one is ENOENT.
    "link-rename-follow": ("link_rename_dangling", "tests", [(FD, OLD, "\tif ((rc = vfs_stat(a, &va))) goto out;\n")]),
    # rename stat the new name through the link: a link to a folder is EISDIR.
    "link-rename-onto-follow": ("link_rename_onto", "tests", [(FD, NEW, "\trc = vfs_stat(b, &vb);\n")]),
    # O_NOFOLLOW not asked of the library: a link to a folder opens it.
    "link-nofollow-open": ("link_open_nofollow", "tests", [(FD, LOOP, "")]),
    # O_NOFOLLOW not sent to the store: a link the library has not noted
    # opens the file it names.
    "link-nofollow-request": ("link_open_unnoted", "tests", [
        (FD, "OP_OPEN | (flags & O_NOFOLLOW ? VFS_REQ_NOFOLLOW : 0)", "OP_OPEN"),
    ]),
    # AT_SYMLINK_NOFOLLOW of utimensat dropped: the file the link names
    # takes the times.
    "link-utimens-follow": ("link_utimens", "tests", [
        (FD, "OP_SETTIMES | (at & AT_SYMLINK_NOFOLLOW ? VFS_REQ_NOFOLLOW : 0)", "OP_SETTIMES"),
    ]),
}
