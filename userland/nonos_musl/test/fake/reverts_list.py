"""The reverts of list_dir of fd.c, in the form of reverts.py: a directory
asked for its children a page at a time (CHILDREN, after the last child of
the page before), never by a prefix narrowed one character at a time, which
named "<dir>/.." after "<dir>/." and was refused EACCES in a rooted process."""

FD = "src/nonos/fd.c"

# list_dir narrowing, as it stood before the pages, and list_dir paging.
NARROWED_TAIL = """static long list_prefix(struct listing *k, const char *dir, char *prefix, size_t pl,
                        size_t children_from, unsigned char *scratch)
{
	unsigned char body[1 + NONOS_PATH_MAX];
	long n = vfs_call(current_pid(), OP_LIST, body, put_path(body, prefix), scratch, VFS_MAX_DATA);
	if (n < 0) return n;
	int full = n > LIST_FULL;
	size_t m = children(dir, scratch, n);
	for (size_t at = 0; at < m;) {
		size_t el = scratch[at];
		int d = el && scratch[at + el] == '/';
		long rc = listing_add(k, scratch + at + 1, el - d, d);
		if (rc) return rc;
		at += 1 + el;
	}
	if (!full || pl >= NONOS_PATH_MAX) return 0;
	if (pl > children_from && prefix[pl - 1] == '/') return 0;   /* "<dir>/<child>/" */
	for (int c = 0x20; c < 0x7f; c++) {
		prefix[pl] = c;
		prefix[pl + 1] = 0;
		long rc = list_prefix(k, dir, prefix, pl + 1, children_from, scratch);
		if (rc) { prefix[pl] = 0; return rc; }
	}
	prefix[pl] = 0;
	return 0;
}

/* The children of directory `dir` into k, which the caller frees. */
static long list_dir(const char *dir, struct listing *k)
{
	char prefix[NONOS_PATH_MAX + 2];
	k->buf = malloc(4096);
	k->len = 0;
	k->cap = 4096;
	unsigned char *scratch = malloc(VFS_MAX_DATA);
	if (!k->buf || !scratch) { free(k->buf); free(scratch); k->buf = 0; return -ENOMEM; }
	/* "<dir>/", where the names of its children begin ("/" for the root): no
	 * sibling that only shares the name of the directory comes back with it. */
	size_t pl = strlen(dir);
	memcpy(prefix, dir, pl + 1);
	if (pl > 1) { prefix[pl++] = '/'; prefix[pl] = 0; }
	long rc = list_prefix(k, dir, prefix, pl, pl, scratch);
	free(scratch);
	if (rc) { free(k->buf); k->buf = 0; }
	return rc;
}

"""
PAGED_TAIL = """/* The children of directory `dir` into k, which the caller frees. */
static long list_dir(const char *dir, struct listing *k)
{
	unsigned char body[1 + NONOS_PATH_MAX + 2 + 256];
	char prefix[NONOS_PATH_MAX + 2], after[256] = "";
	/* "<dir>/", where its children begin ("/" for the root), its length one byte. */
	size_t pl = strlen(dir);
	if (pl >= NONOS_PATH_MAX) return -ENAMETOOLONG;     /* 256 would go as a length of 0 */
	k->buf = malloc(4096);
	k->len = 0, k->cap = 4096;
	unsigned char *scratch = malloc(VFS_MAX_DATA);
	if (!k->buf || !scratch) { free(k->buf); free(scratch); k->buf = 0; return -ENOMEM; }
	memcpy(prefix, dir, pl + 1);
	if (pl > 1) { prefix[pl++] = '/'; prefix[pl] = 0; }
	long n, rc = 0;
	do {
		size_t bl = put_path(body, prefix), al = strlen(after), had = k->len, m, el;
		body[bl++] = LIST_CHILDREN | LIST_LINKS;
		if (al) { body[bl++] = al; memcpy(body + bl, after, al); bl += al; }
		if ((n = vfs_call(current_pid(), OP_LIST, body, bl, scratch, VFS_MAX_DATA)) < 0) { rc = n; break; }
		m = children(dir, scratch, n);
		for (size_t at = 0; at < m && !rc; at += 1 + el) {
			el = scratch[at];
			int d = kid_kind(scratch + at), nl = el - (d != KID_FILE);
			rc = listing_add(k, scratch + at + 1, nl, d);
			memcpy(after, scratch + at + 1, nl);
			after[nl] = 0;
		}
		if (k->len == had) { rc = n > LIST_FULL ? -EIO : 0; break; }
	} while (!rc && n > LIST_FULL);
	free(scratch);
	if (rc) { free(k->buf); k->buf = 0; }
	return rc;
}

"""

LIST_REVERTS = {
    "list-narrowed": ("big_listing", "tests", [(FD, PAGED_TAIL, NARROWED_TAIL)]),
    "list-after": ("wide_listing", "tests", [
        (FD, "\t\tif (al) { body[bl++] = al; memcpy(body + bl, after, al); bl += al; }\n", ""),
    ]),
    "list-pages": ("wide_listing", "tests", [(FD, "} while (!rc && n > LIST_FULL);", "} while (0);")]),
    "list-no-progress": ("wide_listing_no_pages", "tests", [
        (FD, "\t\tif (k->len == had) { rc = n > LIST_FULL ? -EIO : 0; break; }\n", ""),
    ]),
    # A full page that added no child ended the listing short, with no error.
    "list-full-no-progress": ("wide_listing_stuck", "tests", [(FD, "n > LIST_FULL ? -EIO : 0", "0")]),
    # A 255-byte directory went as "<dir>/" with a length byte of 0.
    "list-name-long": ("long_dir_listing", "tests", [
        (FD, "\tif (pl >= NONOS_PATH_MAX) return -ENAMETOOLONG;", "\tif (0) return -ENAMETOOLONG;"),
    ]),
}
