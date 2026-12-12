// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// The safepoint poll of the Zero VM with patch 0011
// (cpu/zero/globalDefinitions_zero.hpp): USE_POLL_BIT_ONLY is true, so
// SafepointMechanism::default_initialize (runtime/safepointMechanism.cpp)
// reserves and protects no polling page.
#include "utilities/globalDefinitions.hpp"

#include <cstdio>

int main() {
#if defined(USE_POLL_BIT_ONLY)
  bool ok = USE_POLL_BIT_ONLY;
#else
  bool ok = false;
#endif
  std::printf("%s USE_POLL_BIT_ONLY is true\n", ok ? "PASS" : "FAIL");
  return ok ? 0 : 1;
}
