/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The main of java-test: the Java launcher of userland/nonos_java with its
 * own main renamed nonos_java_launcher_main (tools/nonos_java/relink.py)
 * and this one in its place. The files the program needs beside it, the
 * runtime image and the suite, are too large to be carried inside it (the
 * kernel loads no program image over 16 MiB, and the store loads far less),
 * so they are one pack in the bundle java-test of the NONOS-TOOLS region,
 * JAVA_TEST_PACK (tools/nonos_seal/test_region.py), its every chunk held by
 * the kernel to the root it baked, so a changed disk fails the read. It is
 * written out under JAVA_TEST_PLACE, which becomes
 * the current directory (unpack.h; a file already there with the carried
 * bytes is left alone, so a resume does not write it again). The VM finds
 * its home from the path of its program, JAVA_HOME/bin/java (patch 0004 of
 * userland/nonos_java), and this program has no path, so an empty file is
 * written there and JAVA_HOME names the placed image. Then the launcher
 * runs, as `java` would be run:
 *   java-test [N | resume]          the runner of JavaTest.java
 *   java-test kotlin [N | resume]   KotlinTest of userland/nonos_kotlin,
 *                                   when the pack carries its jars
 * A pack that does not read or cannot be placed stops the run with the
 * reason and status 2: a broken system under test is never a skip.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "unpack.h"

#ifndef JAVA_TEST_PACK
#define JAVA_TEST_PACK "/toolchains/java-test/java-test.pack"
#endif
#ifndef JAVA_TEST_PLACE
#define JAVA_TEST_PLACE "/tmp/java-test"
#endif
#define ARGS_MAX 64

int nonos_java_launcher_main(int argc, char **argv);

static int refuse(const char *what, const char *path)
{
	printf("java-test: %s %s: %s\n", what, path, strerror(errno));
	fflush(stdout);
	return 2;
}

/* The whole pack in memory, or NULL with errno set. */
static unsigned char *read_pack(const char *path, unsigned long *len)
{
	struct stat st;
	int fd = open(path, O_RDONLY);
	if (fd < 0) return NULL;
	if (fstat(fd, &st) || st.st_size <= 0) {
		close(fd);
		errno = errno ? errno : EINVAL;
		return NULL;
	}
	unsigned char *data = malloc((size_t)st.st_size);
	unsigned long at = 0, size = (unsigned long)st.st_size;
	while (data && at < size) {
		ssize_t r = read(fd, data + at, size - at);
		if (r < 0 && errno == EINTR) continue;
		if (r <= 0) {
			free(data);
			data = NULL;
			errno = r == 0 ? EIO : errno;
			break;
		}
		at += (unsigned long)r;
	}
	close(fd);
	*len = size;
	return data;
}

int main(int argc, char **argv)
{
	static char home[] = JAVA_TEST_PLACE "/jdk";
	static char program[] = JAVA_TEST_PLACE "/jdk/bin/java";
	int kotlin = argc > 1 && !strcmp(argv[1], "kotlin");
	unsigned long len = 0;
	unsigned char *pack = read_pack(JAVA_TEST_PACK, &len);
	if (!pack && (errno == ENOENT || errno == ENOTDIR))
		return refuse("no NONOS-TOOLS region of this image serves the bundle java-test "
			"(make test-image lays it):", JAVA_TEST_PACK);
	if (!pack && errno == EIO)
		return refuse("the region on this disk was changed; the kernel refused a chunk of",
			JAVA_TEST_PACK);
	if (!pack) return refuse("could not read the pack", JAVA_TEST_PACK);
	int placed = unpack_suite(JAVA_TEST_PLACE, pack, len);
	free(pack);
	if (placed) return refuse("could not place the pack under", JAVA_TEST_PLACE);
	if (mkdir("jdk/bin", 0755) && errno != EEXIST) return refuse("could not make", "jdk/bin");
	int fd = open("jdk/bin/java", O_WRONLY | O_CREAT, 0755);
	if (fd < 0 || close(fd)) return refuse("could not write", program);
	if (setenv("JAVA_HOME", home, 1)) return refuse("could not set JAVA_HOME to", home);
	if (kotlin && access("kotlin-test.jar", R_OK)) return refuse("the pack carries no Kotlin suite:", "kotlin-test.jar");
	if (argc - kotlin + 6 > ARGS_MAX) {
		printf("java-test: usage: java-test [kotlin] [resume | N]\n");
		return 2;
	}
	char *args[ARGS_MAX + 1];
	int n = 0;
	args[n++] = program;
	if (kotlin) {
		args[n++] = "-cp";
		args[n++] = "kotlin-stdlib.jar:kotlin-test.jar";
		args[n++] = "KotlinTest";
	} else {
		args[n++] = "--add-opens=java.base/java.lang=ALL-UNNAMED";
		args[n++] = "-cp";
		args[n++] = "java-test.jar:hello.jar";
		args[n++] = "nonos.javatest.JavaTest";
	}
	for (int i = 1 + kotlin; i < argc; i++) args[n++] = argv[i];
	args[n] = NULL;
	return nonos_java_launcher_main(n, args);
}
