/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The types of the auxiliary vector (AT_HWCAP and the rest), which V8 takes
 * from <linux/auxvec.h> before it asks getauxval which features the
 * processor has (deps/v8/src/base/cpu.cc). The NONOS C library names the
 * same types in <elf.h>, and its getauxval answers from the vector its
 * start code keeps.
 */
#ifndef _LINUX_AUXVEC_H
#define _LINUX_AUXVEC_H

#include <elf.h>

#endif
