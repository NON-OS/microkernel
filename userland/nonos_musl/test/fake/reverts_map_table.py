"""The reverts of the joined ranges of map_table.c, in the form of
reverts.py: name -> (test, binary, [(file, fixed, before)])."""

TABLE = "src/nonos/map_table.c"

MAP_TABLE_REVERTS = {
    "map-join": ("map_table_up", "map_table_tests", [
        (TABLE, "\tif (origin && join(base, len, prot, origin)) return;\n", ""),
    ]),
    "map-join-above": ("map_table_down", "map_table_tests", [
        (TABLE, "\t\telse if (maps[i].base == base + len) above = i;\n", ""),
    ]),
    "map-join-both": ("map_table_holes", "map_table_tests", [
        (TABLE, "\tif (below >= 0 && above >= 0) {\n", "\tif (0) {\n"),
    ]),
    "map-join-prot": ("map_table_up", "map_table_tests", [
        (TABLE, " || maps[i].prot != prot) continue;\n", ") continue;\n"),
    ]),
    "map-join-origin": ("map_table_origins", "map_table_tests", [
        (TABLE, "maps[i].origin != origin || ", ""),
    ]),
    "map-grow": ("map_table_many", "map_table_tests", [
        (TABLE, "\tif (i == cap && !grow()) return;\n", "\tif (i == cap) return;\n"),
    ]),
    "map-grow-keep": ("map_table_many", "map_table_tests", [
        (TABLE, "\tmemcpy(bigger, maps, cap * sizeof *bigger);\n", ""),
    ]),
}
