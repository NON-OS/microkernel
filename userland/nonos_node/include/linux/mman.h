/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The mapping and locking constants of <linux/mman.h>, which OpenSSL reads
 * for MLOCK_ONFAULT before it locks its secure heap with mlock2
 * (deps/openssl/openssl/crypto/mem_sec.c). The NONOS C library names each
 * of them in <sys/mman.h>, and the call goes through __nonos_syscall like
 * any other.
 */
#ifndef _LINUX_MMAN_H
#define _LINUX_MMAN_H

#include <sys/mman.h>

#endif
