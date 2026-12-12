// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// The stack guard pages of the Zero VM with patch 0011
// (os/linux/os_linux.inline.hpp): none is made, so no page of a thread
// stack is protected and no fault is needed to find an overflow.
#include "runtime/os.inline.hpp"

#include <cstdio>

int main() {
  bool ok = !os::uses_stack_guard_pages();
  std::printf("%s os::uses_stack_guard_pages is false\n", ok ? "PASS" : "FAIL");
  return ok ? 0 : 1;
}
