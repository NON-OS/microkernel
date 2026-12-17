// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

// ld.lld of the toolchain as a library, for link.rs: what it prints is
// handed back through `put`, 1 for its output and 2 for its errors. Crash
// recovery is on for the call: without it a fatal error of lld ends the
// whole process, with its message unsent.

#include <cstddef>
#include <string>

#include "lld/Common/Driver.h"
#include "llvm/ADT/ArrayRef.h"
#include "llvm/Support/CrashRecoveryContext.h"
#include "llvm/Support/raw_ostream.h"

LLD_HAS_DRIVER(elf)

extern "C" int rustc_test_lld(std::size_t argc, const char *const *argv, void *sink,
                              void (*put)(void *, int, const char *, std::size_t),
                              bool *again) noexcept {
  std::string out, err;
  llvm::raw_string_ostream o(out), e(err);
  llvm::CrashRecoveryContext::Enable();
  lld::Result r = lld::lldMain(llvm::ArrayRef<const char *>(argv, argc), o, e,
                               {{lld::Gnu, &lld::elf::link}});
  llvm::CrashRecoveryContext::Disable();
  o.flush();
  e.flush();
  put(sink, 1, out.data(), out.size());
  put(sink, 2, err.data(), err.size());
  *again = r.canRunAgain;
  return r.retCode;
}
