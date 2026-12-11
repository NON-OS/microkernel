/* A NØNOS app: it counts its runs in a file of its own and says how many. */
#include <errno.h>
#include <stdio.h>

int main(void)
{
	unsigned long runs = 0;
	FILE *f = fopen("runs", "r");
	if (!f && errno != ENOENT) {
		perror("app-name: runs");
		return 1;
	}
	if (f) {
		int read = fscanf(f, "%lu", &runs);
		fclose(f);
		if (read != 1) {
			fprintf(stderr, "app-name: runs: not a count\n");
			return 1;
		}
	}
	runs++;
	f = fopen("runs", "w");
	if (!f || fprintf(f, "%lu\n", runs) < 0 || fclose(f)) {
		perror("app-name: runs");
		return 1;
	}
	printf("app-name has run %lu time(s)\n", runs);
	return 0;
}
