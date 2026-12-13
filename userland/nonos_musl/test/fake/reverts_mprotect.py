"""The reverts of mprotect over MkMprotect (protect.c, map_table.c), in
the form of reverts.py: name -> (test, binary, [(file, fixed, before)])."""

PROTECT = "src/nonos/protect.c"
TABLE = "src/nonos/map_table.c"

KEEP = "\telse if (r == -ENOMEM)\n\t\t__nonos_map_keep(addr, pages);\n"
CALL = "\telse if (!(r = __nonos_trap(MK_MPROTECT, addr, pages, prot, 0, 0, 0)))\n\t\t__nonos_map_reprot(addr, pages, prot);\n" + KEEP

MPROTECT = {
    # The table kept the old protection: MAP_FIXED of it zeroed nothing.
    "mp-table-follows": ("map_protect_keeps", "sys_tests", [
        (PROTECT, CALL, "\telse r = __nonos_trap(MK_MPROTECT, addr, pages, prot, 0, 0, 0);\n"),
    ]),
    # A changed range taken for one mapped zeroed: MAP_FIXED kept its bytes.
    "mp-kept-mark": ("map_protect_keeps", "sys_tests", [
        (TABLE, "now = (prot < 0 ? was : prot) | MAP_KEPT;", "now = prot < 0 ? was | MAP_KEPT : prot;"),
    ]),
    # ENOMEM after a change in part left the table as it was: MAP_FIXED
    # zeroed in place a page now read only.
    "mp-part-kept": ("map_protect_part", "sys_tests", [
        (PROTECT, KEEP, ""),
    ]),
    # The part above the change was forgotten: MAP_FIXED over it refused.
    "mp-split-above": ("map_protect_split", "sys_tests", [
        (TABLE, "\t\tif (hi < re) __nonos_map_add(hi, re - hi, was, origin);   /* the part above */\n", ""),
    ]),
    # A refusal of the kernel still changed the table.
    "mp-refused-kept": ("map_protect_errors", "sys_tests", [
        (PROTECT, CALL, "\telse r = __nonos_trap(MK_MPROTECT, addr, pages, prot, 0, 0, 0), __nonos_map_reprot(addr, pages, prot);\n"),
    ]),
    # Every change mapped afresh, as before MkMprotect: the bytes are gone.
    "mp-in-place": ("map_protect_same", "sys_tests", [
        (PROTECT, "if ((prot & PROT_EXEC) && __nonos_map_find", "if (__nonos_map_find"),
        (PROTECT, " && old == PROT_NONE)\n", ")\n"),
    ]),
    # A length that wraps went to the kernel.
    "mp-wrap-enomem": ("map_protect_bounds", "sys_tests", [
        (PROTECT, "\tif (!pages || addr + pages < addr) return -ENOMEM;\n", ""),
    ]),
    # A bit past read, write and execute went to the kernel.
    "mp-bits-einval": ("map_protect_bounds", "sys_tests", [
        (PROTECT, "\tif (prot & ~(RWX | PROT_SEM)) return -EINVAL;\n", ""),
    ]),
    # PROT_SEM refused, where Linux takes it.
    "mp-sem-taken": ("map_protect_bounds", "sys_tests", [
        (PROTECT, "\tif (prot & ~(RWX | PROT_SEM)) return -EINVAL;\n", "\tif (prot & ~RWX) return -EINVAL;\n"),
    ]),
    # PROT_SEM sent on to the kernel, which refuses it.
    "mp-sem-dropped": ("map_protect_bounds", "sys_tests", [
        (PROTECT, "\tprot &= RWX;\n", ""),
    ]),
    # Execute on PROT_NONE asked of the kernel, which refuses execute gained.
    "mp-none-exec-remap": ("map_protect_none", "sys_tests", [
        (PROTECT, "\tif ((prot & PROT_EXEC) && __nonos_map_find(addr, pages, &old, &origin) && old == PROT_NONE)\n"
                  "\t\tr = __nonos_map_remap(addr, pages, prot, origin);\n\telse if",
                  "\tif"),
    ]),
    # A range mprotect made PROT_NONE taken for one mapped so: execute gained.
    "mp-none-kept-exec": ("map_protect_none", "sys_tests", [
        (TABLE, "(was & ~MAP_KEPT) == prot || was == now) continue;",
         "(was & ~MAP_KEPT) == prot || was == now) continue;\n\t\tif (!prot) { maps[i].prot = 0; continue; }"),
    ]),
}

# The map lock, under ThreadSanitizer: mprotect and the maps of another
# thread both change the table.
MPROTECT_TSAN = {
    "mp-locked-tsan": ("map_protect_while_mapping", "sys_tests", [
        (PROTECT, "\t__nonos_map_take();\n\tif ((prot", "\tif ((prot"),
        (PROTECT, "\t__nonos_map_give();\n\treturn r < 0", "\treturn r < 0"),
    ]),
}
