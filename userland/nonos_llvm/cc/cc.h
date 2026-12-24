/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * cc-test: what its parts share. runner.c runs the steps of steps.c in
 * order and writes one record per step; a step compiles or links through
 * cc_test_drive, which on NONOS is clang and ld.lld of this build in the
 * same process (drive.cpp), and for the Linux reference the clang of the
 * build machine (test/drive_spawn.c).
 */
#ifndef CC_TEST_H
#define CC_TEST_H

#include <stddef.h>
#include <stdio.h>
#include <sys/types.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The outcome of a step. */
enum { CC_PASS, CC_FAIL };

/* Run the clang command `args` (argc words, no program name) with `clang`
 * as the path of the driver, which finds its config and resource headers
 * beside it; 0, or 1 with the reason in why. */
int cc_test_drive(const char *clang, int argc, const char *const *args, char *why, size_t len);

/* Whether `path` is a static position-independent executable with no
 * loader whose dynamic relocations are relative alone (and, with
 * ifunc set, the IRELATIVE of a glibc reference); its count in *relocs. */
int cc_test_elf(const char *path, int ifunc, long *relocs, char *why, size_t len);

/* The size of a path buffer of cc-test. */
#define CC_PATH_MAX 4096

/* The tree at path (a buffer of cap bytes) removed, no link followed, an
 * entry below it found gone taken as removed (tree.c); 0, or -1 and errno. */
int cc_test_rm_tree(char *path, size_t cap);

/* <run>/child/<k> made in dir (CC_PATH_MAX bytes) for run step k, with an
 * empty out/ and a copy of each file of in (ended by a null) at the same
 * relative path (child.c); 0, or 1 with the reason in why. */
int cc_test_child(int k, const char *const *in, char *dir, char *why, size_t len);

/* What the words a program cc-test built write, appended to out (at *have
 * of CC_OUT_MAX), started in dir (steps_run.c); 0 when it exited 0. */
#define CC_OUT_MAX 65536
int cc_test_spawn(const char *const *words, const char *dir, char *out, size_t *have, char *why, size_t len);
/* The same in two halves, so a step can act while the program lives:
 * started with its output on *fd, then read to its end and waited for. */
int cc_test_start(const char *const *words, const char *dir, pid_t *pid, int *fd, char *why, size_t len);
int cc_test_end(pid_t pid, int fd, const char *name, char *out, size_t *have, char *why, size_t len);

/* run.links, run step k, its programs built by the clang at `clang`
 * (links.c); 0, or 1 with why. */
int cc_test_links(const char *clang, int k, int host, char *why, size_t len);

/* testfixture of SQLite built by the clang at `clang` from the drive, and
 * its veryquick suite run as run step k (sqlite.c); 0, or 1 with why. */
int cc_test_sqlite_build(const char *clang, int host, char *why, size_t len);
int cc_test_sqlite_tests(int k, char *why, size_t len);

/* The steps: their count, the name of step i, and running step i. */
extern const int cc_test_steps;
const char *cc_test_step_name(int i);
int cc_test_step(int i, char *why, size_t len);

/* cc-test mark form|sign, argv as main has it, records on `records`: 0, or
 * 2 for a usage error (mark.c). */
int cc_test_mark(FILE *records, int argc, char **argv);

#ifdef __cplusplus
}
#endif
#endif
