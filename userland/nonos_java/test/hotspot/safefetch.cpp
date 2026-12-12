// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// SafeFetch of the Zero VM with patch 0011 (runtime/safefetch.hpp): no
// read, the error value for any address, a mapped one included. Without
// the patch it reads through SafeFetch32_impl and its SIGSEGV handler,
// which this program does not link (hotspot.sh).
#include "runtime/safefetch.hpp"

#include <cstdio>

int main() {
  int word = 5;
  intptr_t wide = 7;
  bool ok = SafeFetch32(&word, -1) == -1 && SafeFetchN(&wide, -2) == -2 &&
            SafeFetch32(reinterpret_cast<int*>(16), -3) == -3;
  std::printf("%s SafeFetch answers the error value without a read\n", ok ? "PASS" : "FAIL");
  return ok ? 0 : 1;
}
