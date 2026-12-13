/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * BoringSSL (crypto/rand/urandom.cc) includes this kernel header for
 * GRND_NONBLOCK and GRND_RANDOM alone; the C library of NONOS defines both
 * in sys/random.h and serves getrandom itself. The Dart build alone reads
 * this directory (runtime.sh), after the headers of the C library.
 */
#ifndef NONOS_DART_LINUX_RANDOM_H
#define NONOS_DART_LINUX_RANDOM_H
#include <sys/random.h>
#endif
