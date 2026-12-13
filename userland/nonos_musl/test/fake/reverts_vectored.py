"""The preadv, pwritev and v2 fixes of reverts.py: the calls of vectored.c
and their dispatch (sys.c), as the exact text each changed."""

VEC = "src/nonos/vectored.c"
SYS = "src/nonos/sys.c"
AT = ("vectored_at", "tests")
V2 = ("vectored_v2", "tests")
REFUSED = ("vectored_refusals", "tests")
ESPIPE_NEXT = ("\tif (acc == (write ? O_RDONLY : O_WRONLY)) return -EBADF;\n"
               "\tlong rc = vec_sum(iov, cnt, &sum);\n\tif (rc || !sum) return rc;\n")

# name: (test, binary, [(file, fixed text, text before the fix)])
VECTORED = {
    "vec-dispatch": ("zig_calls_routed", "sys_tests", [
        (SYS, "__nonos_file_syscall, __nonos_vec_syscall, ", "__nonos_file_syscall, "),
    ]),
    "vec-offset-first": (*REFUSED, [
        (VEC, "\tif (off < (v2 ? AT_POSITION : 0)) return -EINVAL;\n\tstruct nonos_ofd *o = __nonos_fd_get(fd);\n"
              "\tif (!o) return -EBADF;\n",
              "\tstruct nonos_ofd *o = __nonos_fd_get(fd);\n\tif (!o) return -EBADF;\n"
              "\tif (off < (v2 ? AT_POSITION : 0)) return -EINVAL;\n"),
    ]),
    "vec-count": (*REFUSED, [(VEC, "\tif (cnt < 0 || cnt > IOV_MAX) return -EINVAL;\n", "")]),
    "vec-iov-max": (*REFUSED, [(VEC, "cnt < 0 || cnt > IOV_MAX", "cnt < 0")]),
    "vec-negative-length": (*REFUSED, [(VEC, "if (cnt > 1 && (ssize_t)iov[i].iov_len < 0) return -EINVAL;", ";")]),
    "vec-sum": (*REFUSED, [(VEC, "*sum)) return -EFAULT;", "*sum)) return -EINVAL;")]),
    "vec-negative-offset": (*REFUSED, [(VEC, "if (off < (v2 ? AT_POSITION : 0))", "if (off < AT_POSITION)")]),
    "vec-below-position": (*REFUSED, [(VEC, "if (off < (v2 ? AT_POSITION : 0))", "if (off < (v2 ? -2L : 0))")]),
    "vec-espipe": (*REFUSED, [(VEC, "\tif (at && kind != K_FILE) return -ESPIPE;\n", "")]),
    "vec-espipe-first": (*REFUSED, [(VEC, "\tif (at && kind != K_FILE) return -ESPIPE;\n" + ESPIPE_NEXT,
                                       ESPIPE_NEXT + "\tif (at && kind != K_FILE) return -ESPIPE;\n")]),
    "vec-access-mode": (*REFUSED, [(VEC, "\tif (acc == (write ? O_RDONLY : O_WRONLY)) return -EBADF;\n", "")]),
    "vec-no-bytes": (*REFUSED, [(VEC, "if (rc || !sum) return rc;", "if (rc) return rc;")]),
    "vec-end-overflow": (*REFUSED, [(VEC, "\tif (at && off > LONG_MAX - sum) return -EINVAL;\n", "")]),
    "vec-end-before-flags": (*REFUSED, [
        (VEC, "\tif (at && off > LONG_MAX - sum) return -EINVAL;\n\tif (flags & ~HIPRI) return -EOPNOTSUPP;\n",
              "\tif (flags & ~HIPRI) return -EOPNOTSUPP;\n\tif (at && off > LONG_MAX - sum) return -EINVAL;\n"),
    ]),
    "vec-flags": (*REFUSED, [(VEC, "\tif (flags & ~HIPRI) return -EOPNOTSUPP;\n", "")]),
    "vec-known-flags": (*REFUSED, [(VEC, "if (flags & ~HIPRI)", "if (flags & ~0x3fL)")]),
    "vec-hipri": (*V2, [(VEC, "if (flags & ~HIPRI)", "if (flags)")]),
    "vec-offset-advance": (*AT, [(VEC, "iov[i].iov_len, off + done, 0, 0, &h);", "iov[i].iov_len, off, 0, 0, &h);")]),
    "vec-bytes-kept": (*AT, [(VEC, "\t\tif (r < 0) return done ? done : r;\n", "\t\tif (r < 0) return r;\n")]),
    "vec-at-position": (*V2, [(VEC, "int at = !v2 || off != AT_POSITION, h;", "int at = !v2, h;")]),
    "vec-position-moves": (*V2, [(VEC, "write ? SYS_writev : SYS_readv", "write ? SYS_pwrite64 : SYS_pread64")]),
}
