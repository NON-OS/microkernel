// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// The guard bytes of -Xcheck:jni with patch 0011 (memory/guardedMemory.hpp):
// read directly. os::is_readable_range is defined here as it answers with
// the SafeFetch of patch 0011, false for every address (it asks
// os::is_readable_pointer, which reads by SafeFetch32: runtime/os.cpp).
// Without the patch an intact guard does not verify.
#include "memory/guardedMemory.hpp"

#include <cstdio>

bool os::is_readable_range(const void*, const void*) { return false; }

// The name guardedMemory.hpp makes a friend, for its Guard class.
class GuardedMemoryTest {
 public:
  static bool intact() {
    GuardedMemory::Guard guard;
    guard.build();
    return guard.verify();
  }
  static bool overrun() {
    GuardedMemory::Guard guard;
    guard.build();
    reinterpret_cast<u_char*>(&guard)[3] = 0;
    return !guard.verify();
  }
};

int main() {
  bool intact = GuardedMemoryTest::intact();
  bool overrun = GuardedMemoryTest::overrun();
  std::printf("%s an intact guard verifies\n", intact ? "PASS" : "FAIL");
  std::printf("%s a changed guard byte is found\n", overrun ? "PASS" : "FAIL");
  return intact && overrun ? 0 : 1;
}
