/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * unpack.h and pack.c of ruby-test, built for this host by check.sh:
 *   unpack_check DIR    writes the pack compiled in under DIR
 * and prints "unpacked", or "refused: " and the error.
 */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "../unpack.h"

extern const unsigned char ruby_test_pack[], ruby_test_pack_end[];

int main(int argc, char **argv)
{
	if (argc != 2) return 2;
	if (unpack_suite(argv[1], ruby_test_pack, (unsigned long)(ruby_test_pack_end - ruby_test_pack))) {
		printf("refused: %s\n", strerror(errno));
		return 1;
	}
	printf("unpacked\n");
	return 0;
}
