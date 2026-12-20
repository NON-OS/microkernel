"""The reverts of MAP_FIXED over a live mapping (map.c, map_lock.c,
map_table.c), in the form of reverts.py: name -> (test, binary, [(file, fixed, before)])."""

MAP = "src/nonos/map.c"
TABLE = "src/nonos/map_table.c"
MAP_LOCK = "src/nonos/map_lock.c"

LOCKED = ("\t__nonos_map_take();\n\tlong r = fixed == MAP_FIXED", "\tlong r = fixed == MAP_FIXED")
UNLOCKED = ("\t__nonos_map_give();\n\treturn r;\n}\n\nhidden long __nonos_munmap",
            "\treturn r;\n}\n\nhidden long __nonos_munmap")

# map_lock.c on the LOCK of musl, which takes nothing once need_locks is 0.
MUSL_LOCK = [
    (MAP_LOCK, '#include "atomic.h"\n', '#include "lock.h"\n'),
    (MAP_LOCK, "\tif (!a_cas(&word, 0, 1)) return;\n\twhile (a_swap(&word, 2)) "
               "__nonos_trap(MK_FUTEX_WAIT, (long)&word, 2, 0, 0, 0, 0);\n", "\tLOCK(&word);\n"),
    (MAP_LOCK, "\tif (a_swap(&word, 0) == 2) __nonos_trap(MK_FUTEX_WAKE, (long)&word, 0, 0, 0, 0, 0);\n",
               "\tUNLOCK(&word);\n"),
]

MAP_FIXED = {
    # MAP_FIXED over a live range went to MkMmap, which refused it.
    "mf-replace": ("map_fixed_new_prot", "sys_tests", [
        (MAP, "fixed == MAP_FIXED && __nonos_map_touches(addr, len) ? replace(addr, len, prot) : ", ""),
    ]),
    "mf-zero-in-place": ("map_fixed_same_prot_zeroes", "sys_tests", [
        (MAP, "\tif (prot & PROT_WRITE) memset((void *)addr, 0, len);\n", ""),
    ]),
    "mf-same-prot-stays": ("map_fixed_none_stays", "sys_tests", [
        (MAP, "\tif (prot != old) return __nonos_map_remap(addr, len, prot, origin);\n", "\treturn __nonos_map_remap(addr, len, prot, origin);\n"),
    ]),
    "mf-remap-forgets": ("map_fixed_remap_fails", "sys_tests", [
        (MAP, "\tif (r < 0) return r;\n\t__nonos_map_cut(addr, len);\n", "\tif (r < 0) return r;\n"),
    ]),
    "mf-noreplace-eexist": ("map_fixed_noreplace", "sys_tests", [
        (MAP, "flags & MAP_FIXED_NOREPLACE ? MAP_FIXED_NOREPLACE : flags & MAP_FIXED;",
              "flags & MAP_FIXED ? MAP_FIXED : flags & MAP_FIXED_NOREPLACE;"),
    ]),
    "mf-covered-only": ("map_fixed_part_free", "sys_tests", [
        (MAP, "\tif (!__nonos_map_find(addr, len, &old, &origin)) return -ENOMEM;\n",
              "\tif (!__nonos_map_find(addr, len, &old, &origin)) old = -1, origin = 0;\n"),
    ]),
    "mf-one-origin": ("map_fixed_two_maps", "sys_tests", [
        (TABLE, "if (i < 0 || maps[i].origin != *origin) return 0;", "if (i < 0) return 0;"),
    ]),
    "mf-pieces": ("map_fixed_pieces", "sys_tests", [
        (TABLE, "if (i < 0 || maps[i].origin != *origin) return 0;", "if (i < 0 || 1) return 0;"),
    ]),
    "mf-munmap-cuts": ("map_fixed_part_free", "sys_tests", [
        (MAP, "\tif (!r) __nonos_map_cut(addr, len), uncount(len);\n", "\tif (!r) uncount(len);\n"),
    ]),
    "mf-unrecorded-enomem": ("map_fixed_unrecorded", "sys_tests", [
        (MAP, "return fixed == MAP_FIXED ? -ENOMEM : -EEXIST;", "return -EEXIST;"),
    ]),
    "mf-wx-before-unmap": ("map_fixed_wx_kept", "sys_tests", [
        (MAP, "\tif (WX(prot)) return -EINVAL;\n\tlong r = __nonos_trap(MK_MUNMAP", "\tlong r = __nonos_trap(MK_MUNMAP"),
    ]),
    "mf-forget": ("map_fixed_forgotten", "sys_tests", [
        (MAP, "\t__nonos_map_take();\n\t__nonos_map_cut(addr, len);\n\tuncount(len);\n", "\t__nonos_map_take();\n\tuncount(len);\n"),
    ]),
    "mf-stale-dropped": ("map_fixed_stale_dropped", "sys_tests", [
        (MAP, "\t__nonos_map_cut(r, len);   /* MkMmap found it free: a range kept there is stale */\n", ""),
    ]),
    # mmap took no lock: the other thread was handed the hole.
    "mf-hole-locked": ("map_fixed_hole_held", "sys_tests", [(MAP,) + LOCKED, (MAP,) + UNLOCKED]),
    # The map lock was the LOCK of musl, which the leaving thread turns off.
    "mf-lock-own": ("map_lock_last_thread", "sys_tests", MUSL_LOCK),
}

# The same lock, under ThreadSanitizer: both threads read and write the
# table of map_table.c.
MAP_FIXED_TSAN = {
    "mf-hole-locked-tsan": ("map_fixed_hole_held", "sys_tests", [(MAP,) + LOCKED, (MAP,) + UNLOCKED]),
    # The forget of a leaving thread and the maps of the other one, with
    # locking turned off under them.
    "mf-lock-own-tsan": ("map_forget_while_mapping", "sys_tests", MUSL_LOCK),
}

# mprotect over MkMprotect shares the table and the lock (reverts_mprotect.py).
from reverts_mprotect import MPROTECT, MPROTECT_TSAN  # noqa: E402
MAP_FIXED |= MPROTECT
MAP_FIXED_TSAN |= MPROTECT_TSAN

# mmap of a file as a copy (map_file.c).
FILE = "src/nonos/map_file.c"
MAP_FIXED |= {
    "mfile-route": ("map_file_reads", "sys_tests", [
        (MAP, "return __nonos_mmap_file(addr, len, prot, flags, fd, off);", "return -ENODEV;")]),
    "mfile-fill": ("map_file_reads", "sys_tests", [(FILE, "\trc = fill(p, span, fd, off);\n", "")]),
    "mfile-prot": ("map_file_reads", "sys_tests", [
        (FILE, "\tif (!rc && !(prot & PROT_WRITE)) rc = __nonos_mprotect(p, span, prot);\n", "")]),
    "mfile-offset": ("map_file_offset", "sys_tests", [(FILE, "span - at, off + at,", "span - at, at,")]),
    "mfile-shared": ("map_file_refused", "sys_tests", [
        (FILE, "(flags & MAP_TYPE) != MAP_PRIVATE || (prot & PROT_EXEC)", "(prot & PROT_EXEC)")]),
    "mfile-exec": ("map_file_refused", "sys_tests", [
        (FILE, "(flags & MAP_TYPE) != MAP_PRIVATE || (prot & PROT_EXEC)", "(flags & MAP_TYPE) != MAP_PRIVATE")]),
    "mfile-page": ("map_file_refused", "sys_tests", [(FILE, "off < 0 || (off & 4095)", "off < 0")]),
    "mfile-overflow": ("map_file_refused", "sys_tests", [
        (FILE, "\tif (span > (size_t)(LONG_MAX - off)) return -EOVERFLOW;\n", "")]),
    "mfile-write-only": ("map_file_refused", "sys_tests", [
        (FILE, "\tif ((ofd_flags(o) & O_ACCMODE) == O_WRONLY) rc = -EACCES;\n\telse if", "\tif")]),
    "mfile-kind": ("map_file_refused", "sys_tests", [(FILE, "\telse if (o->kind != K_FILE) rc = -ENODEV;\n", "")]),
    "mfile-zero": ("map_file_zero", "sys_tests", [
        (FILE, "\tif (rc == ZEROES) return __nonos_mmap(addr, len, prot, flags | MAP_ANONYMOUS, -1, 0);\n", "")]),
    "mfile-unmap": ("map_file_refused", "sys_tests", [(FILE, "\t__nonos_munmap(p, span);\n", "")]),
}

# shm_open in /tmp/shm (src/mman/shm_open.c).
SHM = "src/mman/shm_open.c"
MAP_FIXED |= {
    "shm-dir": ("shm_named", "sys_tests", [(SHM, '#define SHM_DIR "/tmp/shm"', '#define SHM_DIR "/dev/shm"')]),
    "shm-made": ("shm_named", "sys_tests", [
        (SHM, "\tif (!(flag & O_CREAT) || !mkdir(SHM_DIR, 0777) || errno == EEXIST)\n", "")]),
    "shm-made-once": ("shm_named", "sys_tests", [(SHM, "!mkdir(SHM_DIR, 0777) || errno == EEXIST)", "!mkdir(SHM_DIR, 0777))")]),
    "shm-slash": ("shm_names_refused", "sys_tests", [(SHM, "if (*(p = __strchrnul(name, '/')) || p==name ||", "if (p = __strchrnul(name, 0), p==name ||")]),
}
