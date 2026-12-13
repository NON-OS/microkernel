"""The reverts of MAP_FIXED over a live mapping (map.c, map_lock.c,
map_table.c) and of mprotect to the protection a range has, in the form
of reverts.py: name -> (test, binary, [(file, fixed, before)])."""

MAP = "src/nonos/map.c"
TABLE = "src/nonos/map_table.c"
MAP_LOCK = "src/nonos/map_lock.c"

LOCKED = ("\t__nonos_map_take();\n\tlong r = fixed == MAP_FIXED", "\tlong r = fixed == MAP_FIXED")
UNLOCKED = ("\t__nonos_map_give();\n\treturn r;\n}\n\nhidden long __nonos_munmap",
            "\treturn r;\n}\n\nhidden long __nonos_munmap")

SAME_PROT = ("\tif (__nonos_map_find(addr, len, &old, &origin) && (old == prot || old == PROT_NONE))\n"
             "\t\tr = old == prot ? 0 : remap(addr, len, prot, origin);\n")
NONE_ONLY = ("\tif (__nonos_map_find(addr, len, &old, &origin) && old == PROT_NONE)\n"
             "\t\tr = prot == PROT_NONE ? 0 : remap(addr, len, prot, origin);\n")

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
        (MAP, "\tif (prot != old) return remap(addr, len, prot, origin);\n", "\treturn remap(addr, len, prot, origin);\n"),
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
    # mprotect to the protection a range has was ENOSYS, where Linux answers 0.
    "mp-same-prot": ("map_protect_same", "sys_tests", [(MAP, SAME_PROT, NONE_ONLY)]),
    "mp-same-prot-read": ("map_protect_same_read", "sys_tests", [(MAP, SAME_PROT, NONE_ONLY)]),
    # The same protection mapped anew: what the range held is gone.
    "mp-same-no-remap": ("map_protect_same", "sys_tests", [(MAP, "r = old == prot ? 0 : remap", "r = remap")]),
}

# The same lock, under ThreadSanitizer: both threads read and write the
# table of map_table.c.
MAP_FIXED_TSAN = {
    "mf-hole-locked-tsan": ("map_fixed_hole_held", "sys_tests", [(MAP,) + LOCKED, (MAP,) + UNLOCKED]),
    # The forget of a leaving thread and the maps of the other one, with
    # locking turned off under them.
    "mf-lock-own-tsan": ("map_forget_while_mapping", "sys_tests", MUSL_LOCK),
}
