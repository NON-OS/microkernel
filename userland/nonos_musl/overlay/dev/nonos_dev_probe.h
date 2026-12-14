/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The development probe of the C library (adr/0006, the probe page): two
 * calls the library itself never makes, each one trap with fixed arguments
 * and its answer returned. build.sh makes the object at
 * $NONOS_MUSL/dev/nonos_dev_probe.o, outside the sysroot and never in
 * libc.a; only cc-test links it, held by nonos-native-check --dev.
 */
#ifndef NONOS_DEV_PROBE_H
#define NONOS_DEV_PROBE_H

/* MkProcSpawn with the tool form: a four-byte image that is no ELF and the
 * root "/". A start that holds the bits is refused EPERM until unit 8;
 * one that holds neither is ended. */
long nonos_dev_probe_tool_form(void);

/* MkLocalSign of 64 zero bytes, caps 0 and no output buffer, so no tag is
 * written whatever the answer. */
long nonos_dev_probe_local_sign(void);

#endif
