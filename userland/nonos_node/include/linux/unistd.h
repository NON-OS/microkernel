/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The call numbers of <linux/unistd.h>, which Abseil reads before it calls
 * syscall(SYS_mmap, ...)
 * (deps/v8/third_party/abseil-cpp/absl/base/internal/direct_mmap.h). The
 * NONOS C library names the same numbers in <sys/syscall.h>, and its
 * syscall() hands each one to __nonos_syscall.
 */
#ifndef _LINUX_UNISTD_H
#define _LINUX_UNISTD_H

#include <sys/syscall.h>

#endif
