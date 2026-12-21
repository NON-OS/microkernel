"""The reverts of arc4random.c, in the form of reverts.py:
name -> (test, binary, [(file, fixed, before)])."""

RAND = "src/nonos/arc4random.c"

RAND_REVERTS = {
    "rand-short": ("rand_fills", "rand_tests", [(RAND, "\t\tat += got;\n", "")]),
    "rand-eintr": ("rand_fills", "rand_tests", [(RAND, "\t\t\tif (errno == EINTR) continue;\n", "")]),
    "rand-errno": ("rand_fills", "rand_tests", [(RAND, "\terrno = was;\n", "")]),
    "rand-bias": ("rand_uniform", "rand_tests", [
        (RAND, "\t\tif (r >= floor) return r % bound;\n", "\t\treturn r % bound;\n"),
    ]),
    "rand-bound": ("rand_uniform", "rand_tests", [(RAND, "\tif (bound < 2) return 0;\n", "")]),
    "rand-abort": ("rand_refused", "rand_tests", [(RAND, "\t\t\tabort();\n", "\t\t\treturn;\n")]),
}
