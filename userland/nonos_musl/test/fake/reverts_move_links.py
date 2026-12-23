"""The reverts of rename at a link (do_rename in src/nonos/fd.c), in the
form of reverts.py: each takes back one rule, that rename meets the link
itself and is not sent on to what it names."""

FD = "src/nonos/fd.c"

OLD = "\tif (__nonos_is_link(a) ? (va.flags = 0) : (rc = vfs_stat(a, &va))) goto out;\n"
NEW = "\trc = __nonos_is_link(b) ? (vb.flags = 0) : vfs_stat(b, &vb);\n"

MOVE_LINK_REVERTS = {
    # rename stat the old name through the link: a dangling one is ENOENT.
    "link-rename-follow": ("link_rename_dangling", "tests", [(FD, OLD, "\tif ((rc = vfs_stat(a, &va))) goto out;\n")]),
    # rename stat the new name through the link: a link to a folder is EISDIR.
    "link-rename-onto-follow": ("link_rename_onto", "tests", [(FD, NEW, "\trc = vfs_stat(b, &vb);\n")]),
}
