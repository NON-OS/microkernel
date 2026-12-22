"""The reverts of map_whole.c (__map_file as a copy of the file),
zone_pack.c (a zone out of the pack) and tzif_sound.c (the check of a zone
before musl reads it), in the form of reverts.py:
name -> (test, binary, [(file, fixed, before)])."""

WHOLE, PACK, MAPF = "src/nonos/map_whole.c", "src/nonos/zone_pack.c", "src/time/__map_file.c"
TZIF = "src/nonos/tzif_sound.c"
COPIES, REFUSED, SHORT, ERRORS = "map_whole_copies", "map_whole_refusals", "map_whole_short", "map_whole_errors"
FOUND, MISSING, LIES, CUT = "zone_pack_found", "zone_pack_missing", "zone_pack_lies", "zone_pack_short"
CLOSED, PASSES, BOUNDS, RULES = "zone_pack_closed", "tzif_sound_passes", "tzif_bounds", "tzif_rules"
THROUGH = "tzif_through_map_file"

ZONE_REVERTS = {
    # musl mapped the file shared, which the library refuses with ENODEV.
    "whole-shared": (COPIES, "sys_tests", [
        (MAPF, "\tlong r = __nonos_map_whole(pathname, size);\n",
               "\tlong r = __nonos_syscall(SYS_mmap, 0, 4096, PROT_READ, MAP_SHARED, 0, 0);\n"),
        (MAPF, '#include "../nonos/map_whole.h"\n',
               '#include "../nonos/map_whole.h"\n#include <sys/syscall.h>\n'
               "long __nonos_syscall(long, long, long, long, long, long, long);\n"),
    ]),
    "whole-errno": (REFUSED, "sys_tests", [(MAPF, "\t\terrno = (int)-r;\n", "")]),
    "whole-size": (COPIES, "sys_tests", [(WHOLE, "\t*size = (size_t)len;\n", "")]),
    "whole-bound": (REFUSED, "sys_tests", [(WHOLE, "\tif (len > MAX_COPY) return -EFBIG;\n", "")]),
    "whole-bound-edge": (REFUSED, "sys_tests", [(WHOLE, "if (len > MAX_COPY)", "if (len >= MAX_COPY)")]),
    "whole-map-refused": (REFUSED, "sys_tests", [(WHOLE, "\tif (failed(p)) return p;\n", "")]),
    "whole-eintr": (SHORT, "sys_tests", [(WHOLE, "\t\tif (n == -EINTR) continue;\n", "")]),
    "whole-short": (SHORT, "sys_tests", [(WHOLE, "return n < 0 ? n : -EIO;", "return n;")]),
    "whole-short-unmapped": (SHORT, "sys_tests", [
        (WHOLE, "\t\t\t__nonos_syscall(SYS_munmap, p, (long)len, 0, 0, 0, 0);\n", ""),
    ]),
    "whole-fstat": (ERRORS, "sys_tests", [(WHOLE, "\tif (!failed(r)) r = ", "\tr = ")]),
    "whole-close": (ERRORS, "sys_tests", [(WHOLE, "\t__nonos_syscall(SYS_close, fd, 0, 0, 0, 0, 0);\n", "")]),
    "whole-read-only": (COPIES, "sys_tests", [
        (WHOLE, "\tlong r = __nonos_syscall(SYS_mprotect, p, (long)len, PROT_READ, 0, 0, 0);\n", "\tlong r = 0;\n"),
    ]),
    "whole-read-only-refused": (REFUSED, "sys_tests", [(WHOLE, "\tif (failed(r)) {\n\t\t__nonos", "\tif (0) {\n\t\t__nonos")]),
    "whole-pack-first": (FOUND, "sys_tests", [(WHOLE, "\t\tif (r != -ENOENT) return r;\n", "")]),
    "whole-pack-under-zones": (MISSING, "sys_tests", [
        (WHOLE, "\tif (!strncmp(path, zone_dir, sizeof zone_dir - 1)) {\n", "\tif (1) {\n"),
    ]),
    "whole-no-pack": (FOUND, "sys_tests", [
        (WHOLE, "\t\tlong r = __nonos_zone_from_pack(path + sizeof zone_dir - 1, size);\n", "\t\tlong r = -ENOENT;\n"),
    ]),
    "pack-close": (CLOSED, "sys_tests", [(PACK, "\tsys(SYS_close, fd, 0, 0, 0);\n", "")]),
    "tzif-checked": (THROUGH, "sys_tests", [(MAPF, "!__nonos_tzif_sound(map, *size)", "0")]),
    "tzif-zones-only": (THROUGH, "sys_tests", [(MAPF, '*size >= 4 && !memcmp(map, "TZif", 4) && ', "")]),
    "tzif-unmapped": (THROUGH, "sys_tests", [(MAPF, "\t\t__nonos_syscall(SYS_munmap, r, (long)*size, 0, 0, 0, 0);\n", "")]),
    "tzif-header": (BOUNDS, "sys_tests", [(TZIF, "\tif (n < 44) return 0;\n", "")]),
    "tzif-version-1": (PASSES, "sys_tests", [(TZIF, "if (z[4] != '1') {", "if (1) {")]),
    "tzif-second-header": (BOUNDS, "sys_tests", [(TZIF, "\t\tif (44 + skip + 44 > n) return 0;\n", "")]),
    "tzif-width": (PASSES, "sys_tests", [(TZIF, "width = 8;", "width = 4;")]),
    "tzif-types": (BOUNDS, "sys_tests", [(TZIF, "if (!types || end > n", "if (end > n")]),
    "tzif-end": (BOUNDS, "sys_tests", [(TZIF, "|| end > n || z[end - 1])", "|| z[end - 1])")]),
    "tzif-names-ended": (BOUNDS, "sys_tests", [(TZIF, "|| end > n || z[end - 1])", "|| end > n)")]),
    "tzif-index": (BOUNDS, "sys_tests", [(TZIF, "\t\tif (z[index + i] >= types) return 0;\n", "\t\t;\n")]),
    "tzif-name": (BOUNDS, "sys_tests", [(TZIF, "\t\tif (z[kinds + 6 * i + 5] >= chars) return 0;\n", "\t\t;\n")]),
    "tzif-name-edge": (BOUNDS, "sys_tests", [(TZIF, "z[kinds + 6 * i + 5] >= chars", "z[kinds + 6 * i + 5] > chars")]),
    "tzif-rule": (RULES, "sys_tests", [(TZIF, "return z[n - 1] != '\\n' || footer_sound(z, end, n);", "return 1;")]),
    "tzif-rule-newline": (RULES, "sys_tests", [(TZIF, "if (!nl || memchr(nl, 0, (size_t)(e - nl))) return 0;",
                                                "if (memchr(nl, 0, (size_t)(e - nl))) return 0;")]),
    "tzif-rule-nul": (RULES, "sys_tests", [(TZIF, "if (!nl || memchr(nl, 0, (size_t)(e - nl))) return 0;",
                                            "if (!nl) return 0;")]),
    "tzif-rule-quote": (RULES, "sys_tests", [(TZIF, "\t\tif (!q) return 0;\n", "\t\tif (!q) return 1;\n")]),
    "tzif-rule-second-name": (RULES, "sys_tests", [(TZIF, "\tif (!name(&p, e)) return 0;\n",
                                                    "\tname(&p, e);\n")]),
    "tzif-rule-dst-offset": (RULES, "sys_tests", [(TZIF, "\tif (*p == '+' || *p == '-' || *p - '0' < 10U) offset(&p);\n", "")]),
    "tzif-rule-m-bound": (RULES, "sys_tests", [(TZIF, "\t\t\tif (*p >= e) return 0;\n", "")]),
    "tzif-rule-taken": (RULES, "sys_tests", [(TZIF, "if (++p, !rule(&p, e)) return 0;", "if (++p, !rule(&p, e)) return 1;")]),
    "tzif-rule-second": (RULES, "sys_tests", [(TZIF, "for (int i = 0; i < 2 && *p == ',';", "for (int i = 0; i < 1 && *p == ',';")]),
    "tzif-rule-julian": (RULES, "sys_tests", [(TZIF, "\t\tif (**p == 'J') ++*p;\n", "")]),
    "tzif-rule-slash": (RULES, "sys_tests", [(TZIF, "\tif (**p == '/') ++*p, offset(p);\n", "")]),
    "pack-open": (REFUSED, "sys_tests", [(PACK, "\tif (fd < 0) return fd;\n", "")]),
    "pack-name-empty": (MISSING, "sys_tests", [(PACK, "if (!l || l >= NAME_LEN)", "if (l >= NAME_LEN)")]),
    "pack-name-long": (MISSING, "sys_tests", [(PACK, "if (!l || l >= NAME_LEN)", "if (!l)")]),
    "pack-name-whole": (MISSING, "sys_tests", [(PACK, "if (memcmp(row, name, l) || row[l]) continue;",
                                                "if (memcmp(row, name, l)) continue;")]),
    "pack-head-short": (CUT, "sys_tests", [(PACK, "\tif (n != HEAD_LEN) return n < 0 ? n : -EINVAL;\n", "")]),
    "pack-head-error": (CUT, "sys_tests", [(PACK, "return n < 0 ? n : -EINVAL;", "return -EINVAL;")]),
    "pack-magic": (LIES, "sys_tests", [(PACK, 'memcmp(head, "tzdata", 6) || head[11]', "head[11]")]),
    "pack-version-ended": (LIES, "sys_tests", [(PACK, 'memcmp(head, "tzdata", 6) || head[11]',
                                                'memcmp(head, "tzdata", 6)')]),
    "pack-index-in-head": (LIES, "sys_tests", [(PACK, "if (index < HEAD_LEN || end < data)", "if (end < data)")]),
    "pack-end-order": (LIES, "sys_tests", [(PACK, "if (index < HEAD_LEN || end < data)", "if (index < HEAD_LEN)")]),
    "pack-whole-rows": (LIES, "sys_tests", [(PACK, "if ((data - index) % ENTRY_LEN || ", "if (")]),
    "pack-zone-count": (LIES, "sys_tests", [(PACK, " || (data - index) / ENTRY_LEN > MAX_ZONES)", ")")]),
    "pack-zone-count-edge": (LIES, "sys_tests", [(PACK, "ENTRY_LEN > MAX_ZONES)", "ENTRY_LEN >= MAX_ZONES)")]),
    "pack-index-short": (CUT, "sys_tests", [
        (PACK, "!= (long)want) return -EIO;", "< 0) return -EIO;"),
    ]),
    "pack-zone-start": (LIES, "sys_tests", [(PACK, "if (start > end - data || len", "if (len")]),
    "pack-zone-length": (LIES, "sys_tests", [(PACK, " || len > end - data - start)", ")")]),
}
