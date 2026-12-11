// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

#include "textflag.h"

// func ownTrap(number uintptr) uintptr
TEXT ·ownTrap(SB),NOSPLIT,$0-16
	MOVQ	number+0(FP), AX
	SYSCALL
	MOVQ	AX, ret+8(FP)
	RET
