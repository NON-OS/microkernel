/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The two kernel calls of the start rule (overlay/crt/start_root.h), for
 * crt_tests alone: MkCapCheck of IPC and MkFileRoot. fake_root.c answers
 * them through fake_kernel_hook, which __nonos_trap of fake.c asks first;
 * a binary built without fake_root.c has no hook (weak, so null).
 */
#ifndef FAKE_ROOT_H
#define FAKE_ROOT_H

/* Answers call n into *r and returns 1, or returns 0 to leave it to fake.c. */
int fake_kernel_hook(long n, long a, long b, long c, long *r) __attribute__((weak));

/* MkCapCheck of IPC for this process answers fake_ipc. MkFileRoot of this
 * process writes fake_root_path (also on a failure, so a test sees that a
 * failed answer is never taken) and returns fake_root_answer, or its length
 * when fake_root_answer is 0 and fake_root_path is set; an unrooted process
 * gets 0. Every MkFileRoot is counted in fake_root_asks. */
extern int fake_ipc;
extern const char *fake_root_path;
extern long fake_root_answer, fake_root_asks;

#endif
