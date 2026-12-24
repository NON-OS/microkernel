"""The start blob posix_spawn builds (overlay/src/nonos/start_blob.c and
spawn.c), as the exact text each changed: the bounds of the kernel since
they grew, the refusals past them before any request, and the heap buffer
given back. tests holds each to its test."""

SPAWN = "src/nonos/spawn.c"
BLOB = "src/nonos/start_blob.c"
FITS = "\tif (envc > ENV_VARS_MAX || eb > ENV_BYTES_MAX) return E2BIG;\n"
WORDS = "\treturn 3 + envc + argc + HWCAP_COUNT > WORDS_MAX ? E2BIG : 0;\n"

# name: (test, binary, [(file, fixed text, text before the fix)])
START_BLOB = {
    # The old bound: an environment of 15 KiB refused E2BIG.
    "start-blob-max": ("start_blob_large", "tests", [
        (BLOB, "#define START_MAX 32768", "#define START_MAX 4096"),
    ]),
    # No refusal past the bound: an argument runs off the end of the buffer.
    "start-blob-bound": ("start_blob_past", "tests", [
        (BLOB, "\tif (la > START_MAX || lb > START_MAX || *at + la + lb + 1 > START_MAX) return E2BIG;\n", ""),
    ]),
    # The buffer of a start kept: each start leaks START_MAX of heap.
    "start-blob-free": ("start_blob_large", "tests", [
        (SPAWN, "\tfree(blob);\n", ""),
    ]),
    # The environment bytes unchecked: 17 KiB goes to a kernel that refuses it.
    "start-env-bytes": ("start_blob_past", "tests", [
        (BLOB, FITS, "\tif (envc > ENV_VARS_MAX) return E2BIG;\n"),
    ]),
    # The count of variables unchecked: 257 go to the kernel.
    "start-env-vars": ("start_blob_vars", "tests", [
        (BLOB, FITS, "\tif (eb > ENV_BYTES_MAX) return E2BIG;\n"),
    ]),
    # The words unchecked: 1020 arguments go to a kernel that refuses them.
    "start-words": ("start_blob_words", "tests", [
        (BLOB, WORDS, "\treturn 0;\n"),
    ]),
    # The hwcap words not counted: one argument too many goes.
    "start-words-hwcap": ("start_blob_words", "tests", [
        (BLOB, "#define HWCAP_COUNT 2\n", "#define HWCAP_COUNT 0\n"),
    ]),
    # One word short: 1019 arguments, inside the bound, refused.
    "start-words-short": ("start_blob_words", "tests", [
        (BLOB, WORDS, "\treturn 3 + envc + argc + HWCAP_COUNT >= WORDS_MAX ? E2BIG : 0;\n"),
    ]),
}
