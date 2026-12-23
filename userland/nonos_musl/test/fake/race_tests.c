/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Two races ThreadSanitizer is to report once their fix is taken out (the
 * TSAN stage of run.sh). Every call of either thread takes the locks of the
 * fd table and the fake services, and those order the two threads, so a
 * race is only seen when their two accesses fall between the same pair of
 * locks. One round in some thousands does, so each thread starts behind a
 * barrier with the other and keeps on for as long as it runs: a race is
 * then seen every run, not most runs.
 */
#define _GNU_SOURCE
#include <fcntl.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/ioctl.h>
#include <sys/syscall.h>
#include <termios.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

static pthread_barrier_t start;
static int done;

/* fcntl F_SETFL and FIONBIO from two threads on one description: neither
 * may lose the bit of the other, nor race. */
#define FL_ROUNDS 100000
static long fl_fd;

static void *fl_append(void *arg)
{
	(void)arg;
	pthread_barrier_wait(&start);
	for (int i = 0; i < FL_ROUNDS; i++)
		fs(SYS_fcntl, fl_fd, F_SETFL, O_APPEND | (i & 1 ? O_NONBLOCK : 0), 0);
	fs(SYS_fcntl, fl_fd, F_SETFL, O_APPEND, 0);
	return 0;
}

static void *fl_nbio(void *arg)
{
	(void)arg;
	pthread_barrier_wait(&start);
	for (int i = 0; i < FL_ROUNDS; i++) {
		int on = i & 1;
		fs(SYS_ioctl, fl_fd, FIONBIO, (long)&on, 0);
	}
	return 0;
}

int flags_race(void)
{
	pthread_t t[2];
	fake_identity = FAKE_BY_PROCESS;
	fl_fd = fs(SYS_openat, AT_FDCWD, (long)"/f", O_RDWR | O_CREAT, 0644);
	CHECK(fl_fd >= 0, "open: %ld", fl_fd);
	pthread_barrier_init(&start, 0, 2);
	pthread_create(&t[0], 0, fl_append, 0);
	pthread_create(&t[1], 0, fl_nbio, 0);
	pthread_join(t[0], 0);
	pthread_join(t[1], 0);
	pthread_barrier_destroy(&start);
	long f = fs(SYS_fcntl, fl_fd, F_GETFL, 0, 0);
	CHECK(f >= 0 && (f & O_APPEND), "O_APPEND was lost: flags %lx", f);
	return 0;
}

/* A read mapping its input by c_iflag while another thread changes the
 * settings: neither may race. The setter keeps on until every key the
 * fake console holds is read, two bytes a key. */
#define TTY_KEYS 32000

static void *tty_setter(void *arg)
{
	struct termios t;
	(void)arg;
	fs(SYS_ioctl, 0, TCGETS, (long)&t, 0);
	pthread_barrier_wait(&start);
	while (!__atomic_load_n(&done, __ATOMIC_ACQUIRE)) {
		t.c_iflag ^= ICRNL;
		fs(SYS_ioctl, 0, TCSETS, (long)&t, 0);
	}
	return 0;
}

int tty_race(void)
{
	static char in[2 * TTY_KEYS];
	char buf[8];
	pthread_t th;
	for (int i = 0; i < TTY_KEYS; i++) { in[2 * i] = '\r'; in[2 * i + 1] = 0; }
	fake_console(7, in, sizeof in);
	pthread_barrier_init(&start, 0, 2);
	pthread_create(&th, 0, tty_setter, 0);
	pthread_barrier_wait(&start);
	for (int i = 0; i < TTY_KEYS; i++) {
		long r = fs(SYS_read, 0, (long)buf, 1, 0);
		if (r != 1 || (buf[0] != '\r' && buf[0] != '\n')) __atomic_store_n(&done, 1, __ATOMIC_RELEASE);
		CHECK(r == 1 && (buf[0] == '\r' || buf[0] == '\n'), "read %ld", r);
	}
	__atomic_store_n(&done, 1, __ATOMIC_RELEASE);
	pthread_join(th, 0);
	pthread_barrier_destroy(&start);
	return 0;
}
