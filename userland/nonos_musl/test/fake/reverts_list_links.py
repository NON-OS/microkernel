"""The reverts of the link mark in a listing (src/nonos/list_kids.c and
list_dir and getdents in fd.c), in the form of reverts.py. Each takes one
rule back out: the LINKS flag, the mark read off the end of a name, the
name holding a NUL elsewhere dropped, the bare name sent as the page to
follow, a directory winning over a link, DT_LNK, LIST_FULL as it was, and
the refusal of an old server kept."""

FD = "src/nonos/fd.c"
KIDS = "src/nonos/list_kids.c"

ASK = "\t\tif ((n = vfs_call(current_pid(), OP_LIST, body, bl, scratch, VFS_MAX_DATA)) < 0) { rc = n; break; }\n"
# A server that refused LINKS asked again without it, so links read as files.
ASK_AGAIN = ("\t\tif ((n = vfs_call(current_pid(), OP_LIST, body, bl, scratch, VFS_MAX_DATA)) == -EINVAL) {\n"
             "\t\t\tbody[bl - 1 - (al ? 1 + al : 0)] = LIST_CHILDREN;\n"
             "\t\t\tn = vfs_call(current_pid(), OP_LIST, body, bl, scratch, VFS_MAX_DATA);\n"
             "\t\t}\n"
             "\t\tif (n < 0) { rc = n; break; }\n")
ADD = ("\tk->buf[k->len] = nl + (kind != KID_FILE);\n"
       "\tmemcpy(k->buf + k->len + 1, name, nl);\n"
       "\tif (kind != KID_FILE) k->buf[k->len + 1 + nl] = kind == KID_DIR ? '/' : 0;\n")

LIST_LINK_REVERTS = {
    "list-links-flag": ("list_link_type", "tests", [
        (FD, "\t\tbody[bl++] = LIST_CHILDREN | LIST_LINKS;\n", "\t\tbody[bl++] = LIST_CHILDREN;\n"),
    ]),
    "list-links-mark": ("list_link_type", "tests", [
        (KIDS, "\t\tint link = l && !name[l - 1];\n", "\t\tint link = 0;\n"),
    ]),
    "list-links-nul": ("list_link_nul", "tests", [(KIDS, "\t\tif (memchr(name, 0, l)) continue;\n", "")]),
    # The kind kept on the name: after "y/" the store skips "y.a" and "y-1".
    "list-links-after": ("list_link_pages", "tests", [
        (FD, "\t\t\tmemcpy(after, scratch + at + 1, nl);\n\t\t\tafter[nl] = 0;\n",
         "\t\t\tmemcpy(after, scratch + at + 1, el);\n\t\t\tafter[el] = 0;\n"),
    ]),
    # listing_add with two kinds, as before: a link was kept as a file.
    "list-links-kind": ("list_link_type", "tests", [
        (KIDS, ADD, ADD.replace("kind != KID_FILE", "kind == KID_DIR").replace("kind == KID_DIR ? '/' : 0", "'/'")),
    ]),
    "list-links-dir-wins": ("list_link_merge", "tests", [
        (KIDS, "\t\t\tif (kind == KID_DIR) out = make_dir(buf, found, out);\n", ""),
    ]),
    "list-links-dir-wins-page": ("list_link_pages", "tests", [
        (KIDS, "\t\tif (kind == KID_DIR) k->len = make_dir(k->buf, found, k->len);\n", ""),
    ]),
    # A link grew a '/' after its mark, as a file does, and read "x\0/".
    "list-links-dir-mark": ("list_link_merge", "tests", [
        (KIDS, "\tif (kid_kind(buf + at) == KID_LINK) { buf[at + el] = '/'; return len; }\n", ""),
    ]),
    "list-links-dt": ("list_link_type", "tests", [(FD, "DT_REG, DT_DIR, DT_LNK }", "DT_REG, DT_DIR, DT_REG }")]),
    # One byte more for the mark, which the length byte already counts.
    "list-links-full": ("list_link_full", "tests", [
        (FD, "#define LIST_FULL (VFS_MAX_DATA - 1 - 255)", "#define LIST_FULL (VFS_MAX_DATA - 1 - 256)"),
    ]),
    "list-links-old": ("list_link_old", "tests", [(FD, ASK, ASK_AGAIN)]),
}
