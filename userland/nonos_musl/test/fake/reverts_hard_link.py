"""The reverts of hard links (src/nonos/hard_link.c, hard_link_place.c and
their calls in fd.c), in the form of reverts.py. Each takes one check of
link and linkat out, or puts it after the one Linux makes after it."""

FD = "src/nonos/fd.c"
HL = "src/nonos/hard_link.c"
PLACE = "src/nonos/hard_link_place.c"

LINKAT = "\tcase SYS_linkat: return __nonos_linkat(a, (const char *)b, c, (const char *)d, e);\n"
FOLLOW = "\tint follow = (flags & AT_SYMLINK_FOLLOW) || dir_form(old);\n"
SOURCE = "\tif ((rc = source(olddirfd, old, flags, &from))) return rc;\n"
NEW = "\tif ((rc = new_name(newdirfd, new, to, &at))) return rc;\n"
OLD_STAT = "\trc = __nonos_fstatat(dirfd, old, &k, follow ? 0 : AT_SYMLINK_NOFOLLOW);\n\tif (rc) return rc;\n"
EMPTY = "\tif (!*old) return flags & AT_EMPTY_PATH ? source_fd(dirfd, m) : -ENOENT;\n"
RESOLVE = "\tif ((rc = __nonos_resolve(dirfd, new, path))) return rc;\n"
DOT = "\tif (form == 2) return rc ? rc : S_ISDIR(k.st_mode) ? -EEXIST : -ENOTDIR;\n"
RO = '\tif (below(to, "/capsules") || below(to, "/etc/nonos-recon") || below(to, "/pkg")) return -EACCES;\n'

HARD_LINK_REVERTS = {
    # link and linkat routed to EPERM before any check, as before.
    "hard-link-eperm": ("hard_names", "tests", [
        (FD, "\tcase SYS_link: return __nonos_linkat(AT_FDCWD, (const char *)a, AT_FDCWD, (const char *)b, 0);\n",
         "\tcase SYS_link: return -EPERM;\n"),
    ]),
    "hard-linkat-eperm": ("hard_names", "tests", [(FD, LINKAT, "\tcase SYS_linkat: return -EPERM;\n")]),
    "hard-linkat-flags": ("hard_names", "tests", [(FD, LINKAT, LINKAT.replace(", e);", ", 0);"))]),
    "hard-linkat-dirfd": ("hard_empty_path", "tests", [(FD, LINKAT, LINKAT.replace("(a,", "(AT_FDCWD,"))]),
    "hard-flags": ("hard_names", "tests", [
        (HL, "\tif (flags & ~(AT_SYMLINK_FOLLOW | AT_EMPTY_PATH)) return -EINVAL;\n", ""),
    ]),
    "hard-efault": ("hard_names", "tests", [(HL, "\tif (!old) return -EFAULT;\n", "")]),
    # The lookup of the source: taken out, always following, never following,
    # or blind to a last part that asks for a directory.
    "hard-old-stat": ("hard_names", "tests", [(HL, OLD_STAT, "\t__nonos_fstatat(dirfd, old, &k, 0);\n")]),
    "hard-follow-always": ("hard_names", "tests", [(HL, FOLLOW, "\tint follow = 1;\n")]),
    "hard-follow-flag": ("hard_names", "tests", [(HL, FOLLOW, "\tint follow = dir_form(old);\n")]),
    "hard-follow-dir": ("hard_names", "tests", [(HL, FOLLOW, "\tint follow = flags & AT_SYMLINK_FOLLOW;\n")]),
    "hard-old-dir": ("hard_names", "tests", [
        (HL, "\tif (dir_form(old) && !S_ISDIR(k.st_mode)) return -ENOTDIR;\n", ""),
    ]),
    "hard-dot-slash": ("hard_names", "tests", [(HL, "\twhile (m > 1 && s[m - 1] == '/') m--;\n", "")]),
    "hard-dot-form": ("hard_names", "tests", [
        (HL, '\tif ((m >= 2 && !strncmp(s + m - 2, "/.", 2)) || (m >= 3 && !strncmp(s + m - 3, "/..", 3))) return 2;\n', ""),
    ]),
    # An empty source: the flag ignored either way.
    "hard-empty-flag": ("hard_empty_path", "tests", [(HL, EMPTY, EMPTY.replace("flags & AT_EMPTY_PATH", "0"))]),
    "hard-empty-always": ("hard_empty_path", "tests", [(HL, EMPTY, EMPTY.replace("flags & AT_EMPTY_PATH", "1"))]),
    # The handle: the working folder not taken, a closed one not refused, a
    # folder or a handle outside the vfs misplaced.
    "hard-fd-cwd": ("hard_empty_path", "tests", [
        (HL, "\t\trc = __nonos_resolve(AT_FDCWD, \".\", path);\n", "\t\trc = -EBADF;\n"),
    ]),
    "hard-fd-badf": ("hard_empty_path", "tests", [(HL, "\t\tif (!o) return -EBADF;\n", "")]),
    "hard-fd-kind": ("hard_empty_path", "tests", [
        (HL, "int vfs = o->kind == K_FILE || o->kind == K_DIR;", "int vfs = o->kind == K_FILE;"),
    ]),
    "hard-fd-other": ("hard_empty_path", "tests", [(HL, "\t\tif (!vfs) return *m = NONOS_M_OTHER, 0;\n", "")]),
    "hard-fd-mount": ("hard_empty_path", "tests", [
        (HL, "\tif (!rc) *m = __nonos_link_mount(&k, path);\n", "\tif (!rc) *m = NONOS_M_STORE;\n"),
    ]),
    "hard-device": ("hard_mounts", "tests", [(PLACE, "\tif (S_ISCHR(k->st_mode)) return NONOS_M_OTHER;\n", "")]),
    # The mount of a source or a folder read from its path alone, so a link
    # is placed as itself; or from the number alone, when the vfs sent none.
    "hard-number": ("hard_mounts", "tests", [(PLACE, "\tif (k->st_ino == path_ino(path)) {\n", "\tif (1) {\n")]),
    "hard-no-number": ("hard_mounts", "tests", [(PLACE, "\tif (k->st_ino == path_ino(path)) {\n", "\tif (0) {\n")]),
    # Bit 62 read before bit 63: a /pkg number that holds both is placed
    # on /toolchains.
    "hard-bit-order": ("hard_mounts", "tests", [
        (PLACE, "\tif (k->st_ino & PKG_BIT) return NONOS_M_PKG;\n\treturn k->st_ino & BUNDLE_BIT ? NONOS_M_TOOLCHAINS : NONOS_M_STORE;\n",
         "\tif (k->st_ino & BUNDLE_BIT) return NONOS_M_TOOLCHAINS;\n\treturn k->st_ino & PKG_BIT ? NONOS_M_PKG : NONOS_M_STORE;\n"),
    ]),
    "hard-parent-mount": ("hard_mounts", "tests", [
        (HL, "\tif (!rc) *m = __nonos_link_mount(&k, up);\n", "\tif (!rc) *m = NONOS_M_STORE;\n"),
    ]),
    # The new name: taken, an error passed on, its folder, its last part.
    "hard-eexist": ("hard_names", "tests", [(HL, "\tif (!rc) return -EEXIST;\n", "")]),
    "hard-new-error": ("hard_names", "tests", [(HL, "\tif (rc != -ENOENT) return rc;\n", "")]),
    "hard-parent": ("hard_names", "tests", [(HL, "\tif ((rc = parent_of(path, m))) return rc;\n", "\tparent_of(path, m);\n")]),
    "hard-root-parent": ("hard_names", "tests", [(HL, "n ? n : 1", "n")]),
    "hard-new-slash": ("hard_names", "tests", [(HL, "\treturn form ? -ENOENT : 0;\n", "\treturn 0;\n")]),
    "hard-new-dot": ("hard_names", "tests", [(HL, DOT, "")]),
    "hard-new-dot-follow": ("hard_names", "tests", [
        (HL, "form == 2 ? 0 : AT_SYMLINK_NOFOLLOW", "AT_SYMLINK_NOFOLLOW"),
    ]),
    # The order: the new name looked up before the source, or the mount of
    # the new name asked before whether it is taken.
    "hard-order": ("hard_names", "tests", [(HL, SOURCE + NEW, NEW + SOURCE)]),
    "hard-order-erofs": ("hard_mounts", "tests", [
        (HL, RESOLVE, RESOLVE + '\tif (!strncmp(path, "/toolchains/", 12)) return -EROFS;\n'),
    ]),
    # The mounts: EROFS, EXDEV and EACCES each taken out, a tree left out of
    # the list, /pkg read as the store, a name matched by its first letters.
    "hard-erofs": ("hard_mounts", "tests", [(PLACE, "\tif (at == NONOS_M_TOOLCHAINS) return -EROFS;\n", "")]),
    "hard-exdev": ("hard_mounts", "tests", [(PLACE, "\tif (from != at) return -EXDEV;\n", "")]),
    "hard-eacces": ("hard_mounts", "tests", [(PLACE, RO, "")]),
    "hard-eacces-capsules": ("hard_mounts", "tests", [(PLACE, RO, RO.replace('below(to, "/capsules") || ', ""))]),
    "hard-eacces-recon": ("hard_mounts", "tests", [
        (PLACE, RO, RO.replace(' || below(to, "/etc/nonos-recon")', "")),
    ]),
    "hard-eacces-pkg": ("hard_mounts", "tests", [(PLACE, RO, RO.replace(' || below(to, "/pkg")', ""))]),
    "hard-pkg-mount": ("hard_implicit", "tests", [
        (PLACE, '\t\treturn below(path, "/pkg") ? NONOS_M_PKG : NONOS_M_STORE;\n', "\t\treturn NONOS_M_STORE;\n"),
    ]),
    "hard-toolchains-path": ("hard_implicit", "tests", [
        (PLACE, '\t\tif (below(path, "/toolchains")) return NONOS_M_TOOLCHAINS;\n', ""),
    ]),
    "hard-component": ("hard_mounts", "tests", [
        (PLACE, "!strncmp(path, top, n) && (!path[n] || path[n] == '/')", "!strncmp(path, top, n)"),
    ]),
}
