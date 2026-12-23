"""The reverts of realpath of the overlay and of root_prefix.c, in the form
of reverts.py. The walk of musl asks no readlink of a prefix at or above the
root of a rooted process, which the root gate refuses (EACCES), and asks it
of every other prefix, so a link is followed and an EACCES is an error."""
from realpath_musl import MUSL_REALPATH

RP = "src/misc/realpath.c"
ROOT = "src/nonos/root_prefix.c"

# The function of the overlay goes on, unused, below the one put back.
HEAD = "char *realpath(const char *restrict filename, char *restrict resolved)\n{\n"
KEPT = "__attribute__((unused)) static char *rooted_walk(const char *restrict filename, char *restrict resolved)\n{\n"
SKIP = "\t\tif (__nonos_root_holds(output, q+l, root, rl)) goto skip_readlink;\n"

# The realpath by its text alone, before the walk came back: folded, then the
# whole path looked up, no readlink at all, so no link was ever followed.
LEXICAL = """#include <fcntl.h>
#include <sys/stat.h>
#include "kstat.h"
#include "../nonos/fd.h"
char *realpath(const char *restrict filename, char *restrict resolved)
{
	char out[NONOS_PATH_MAX + 1];
	struct kstat k;
	long rc;
	if (!filename) { errno = EINVAL; return 0; }
	if ((rc = __nonos_resolve(AT_FDCWD, filename, out)) || (rc = __nonos_fstatat(AT_FDCWD, out, &k, 0))) {
		errno = -rc;
		return 0;
	}
	if (resolved) return strcpy(resolved, out);
	return strdup(out);
}
"""

REALPATH_REVERTS = {
    # The walk of musl as it is: readlink of "/tmp" first, refused EACCES.
    "realpath-musl": ("realpath_rooted", "tests", [(RP, HEAD, MUSL_REALPATH + KEPT)]),
    # No root check: the same readlink above the root.
    "realpath-root-check": ("realpath_rooted", "tests", [(RP, SKIP, "")]),
    # Every EACCES read as no link, in place of the root check.
    "realpath-every-eacces": ("realpath_link", "tests", [
        (RP, SKIP, ""),
        (RP, "\t\t\tif (errno != EINVAL) return 0;", "\t\t\tif (errno != EINVAL && errno != EACCES) return 0;"),
    ]),
    # The path by its text, a link never followed.
    "realpath-lexical": ("realpath_unrooted", "tests", [(RP, HEAD, LEXICAL + KEPT)]),
    # MkFileRoot asked without IPC, which the kernel refuses by ending the caller.
    "root-ipc-first": ("r1_file_root", "crt_tests", [
        (ROOT, "\tif (__nonos_trap(MK_CAP_CHECK, __nonos_pid, CAP_IPC, 0, 0, 0, 0) != 1) return 0;\n", ""),
    ]),
    # A root of "/" read as a root.
    "root-slash": ("r1_file_root", "crt_tests", [(ROOT, "if (n <= 1 ||", "if (n <= 0 ||")]),
    # A prefix of the root text held whatever name it ends in: /tmp/rust.
    "root-whole-names": ("r2_root_holds", "crt_tests", [
        (ROOT, "\treturn q == 1 || q == rl || root[q] == '/';", "\treturn 1;"),
    ]),
    # A trailing slash kept: "/tmp/" not held.
    "root-trailing-slash": ("r2_root_holds", "crt_tests", [
        (ROOT, "\tif (q > 1 && p[q - 1] == '/') q--;\n", ""),
    ]),
}
