"""The reverts of unlink and rmdir at a link (do_unlinkat and getdents in
src/nonos/fd.c), in the form of reverts.py: each takes back one rule of
Linux, that unlink and rmdir act on the link itself and never on what it
names, and that a file open by a link outlives its unlink."""

FD = "src/nonos/fd.c"

CHECK = "\tif (!(flags & AT_REMOVEDIR) && __nonos_lstat_link(path, &k) && !vfs_stat(path, &v) && (v.flags & 1))\n"
BAD = "\tif (flags & ~AT_REMOVEDIR) return -EINVAL;\n"
TAKE = "\trc = flags & AT_REMOVEDIR ? remove_dir(path) : take_name(path);\n"

UNLINK_LINK_REVERTS = {
    # unlink stat through the link, so a link to a folder was EISDIR.
    "link-unlink-follow": ("link_unlink_dir", "tests", [
        (FD, CHECK, CHECK.replace(" && __nonos_lstat_link(path, &k)", "")),
        (FD, "\tstruct kstat k;\n\tstruct vstat v;\n\tlong rc = __nonos_resolve(dirfd, upath, path);\n",
         "\tstruct vstat v;\n\tlong rc = __nonos_resolve(dirfd, upath, path);\n"),
    ]),
    # rmdir took a link away as unlink does, where the store says ENOTDIR.
    "link-rmdir-unlinks": ("link_unlink_dir", "tests", [(FD, TAKE, "\trc = take_name(path);\n")]),
    # A link went at once, so a file open by it lost the name fstat asks by.
    "link-unlink-at-once": ("link_unlink_open", "tests", [
        (FD, BAD, BAD + "\tif (!(flags & AT_REMOVEDIR) && !__nonos_lstat_link(path, &k)) return vfs_path_op(OP_UNLINK, path);\n"),
    ]),
    # Only a file was hidden, so the link a file was opened by showed.
    "link-unlink-hidden": ("link_unlink_open", "tests", [
        (FD, "if (type != DT_DIR && nl > sizeof HIDDEN_PREFIX - 1", "if (type == DT_REG && nl > sizeof HIDDEN_PREFIX - 1"),
    ]),
}
