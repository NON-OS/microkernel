// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

#include "textflag.h"

// func ownTrap(number uintptr) uintptr
TEXT ·ownTrap(SB),NOSPLIT,$0-16
	MOVD	number+0(FP), R8
	SVC
	MOVD	R0, ret+8(FP)
	RET
