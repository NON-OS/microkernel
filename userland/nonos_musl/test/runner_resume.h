/*
 * libc-test resume: reads AT_FILE, the mark runner.c keeps, and returns the
 * test to start from, charging a test found running there as a crash or a
 * timeout. Included by runner.c after its counts and AT_FILE.
 */
/* Where the last batch left off; returns the index to start from. */
static int resume(int n, int *first)
{
	FILE *f = fopen(AT_FILE, "r");
	int at, from = 0;
	char state;
	if (f && fscanf(f, "%d %c %d %d %d %d %d", &at, &state, &counts[C_PASS],
	                &counts[C_FAIL], &counts[C_CRASH], &counts[C_TIMEOUT], &counts[C_KNOWN]) == 7
	    && at >= 0 && at <= n) {
		*first = 0;
		if (state == 'n') {
			from = at;
		} else if (state == 'd') {
			from = n;
		} else {
			if (at < n && state == 't') {
				counts[C_TIMEOUT]++;
				record("FAIL %s (timed out after %d s)\n", t_table[at].name, TEST_SECONDS);
			} else if (at < n) {
				counts[C_CRASH]++;
				record("CRASH %s\n", t_table[at].name);
			}
			from = at + 1;
		}
	}
	if (f) fclose(f);
	return from;
}
