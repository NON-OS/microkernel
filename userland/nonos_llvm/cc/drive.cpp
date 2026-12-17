// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// cc_test_drive on NONOS: the clang driver of this build in this process.
// A compile job runs as clang -cc1 in the same process (CC1Main, as the
// clang program runs it), and a link job is handed to ld.lld of this build
// as a library (lld::lldMain) with the arguments the driver made for it
// from the config beside `clang`. Nothing is started as a child: a program
// on NONOS starts another only from its signed files, with ProcessSpawn,
// and cc-test holds neither (adr/0006). The driver turns in-process -cc1
// off for a command of more than one job; every -cc1 job is set back in
// process here, and a job that is neither -cc1 nor the link is refused.

#include "cc.h"

#include "clang/Basic/Diagnostic.h"
#include "clang/Basic/DiagnosticIDs.h"
#include "clang/Basic/DiagnosticOptions.h"
#include "clang/Driver/Compilation.h"
#include "clang/Driver/Driver.h"
#include "clang/Driver/Job.h"
#include "clang/Driver/Tool.h"
#include "clang/Frontend/TextDiagnosticPrinter.h"
#include "lld/Common/Driver.h"
#include "llvm/ADT/ArrayRef.h"
#include "llvm/ADT/SmallVector.h"
#include "llvm/Support/Allocator.h"
#include "llvm/Support/CommandLine.h"
#include "llvm/Support/CrashRecoveryContext.h"
#include "llvm/Support/TargetSelect.h"
#include "llvm/Support/VirtualFileSystem.h"
#include "llvm/TargetParser/Host.h"
#include "llvm/Support/raw_ostream.h"

#include <cstdio>
#include <memory>
#include <string>

LLD_HAS_DRIVER(elf)

// clang/tools/driver/cc1_main.cpp, linked into cc-test (CMakeLists.txt).
int cc1_main(llvm::ArrayRef<const char *> Argv, const char *Argv0, void *MainAddr);

namespace {

// The words of a -cc1 job as the driver hands them: the clang path, then
// "-cc1", then the job. As ExecuteCC1Tool of the clang program: every
// global option is set back to its default, so an -mllvm value of one job
// does not reach the next in this process, and response files are
// expanded. -no-disable-free comes last, so each job frees what it made
// instead of leaving it for an exit that is far off.
int cc1(llvm::SmallVectorImpl<const char *> &argv) {
  llvm::cl::ResetAllOptionOccurrences();
  llvm::BumpPtrAllocator alloc;
  llvm::cl::ExpansionContext expand(alloc, llvm::cl::TokenizeGNUCommandLine);
  if (llvm::Error err = expand.expandResponseFiles(argv)) {
    llvm::errs() << llvm::toString(std::move(err)) << '\n';
    return 1;
  }
  argv.push_back("-no-disable-free");
  return cc1_main(llvm::ArrayRef<const char *>(argv).slice(1), argv[0],
                  reinterpret_cast<void *>(&cc1));
}

bool lld_can_run = true;

int link(const clang::driver::Command &job, char *why, size_t len) {
  if (!lld_can_run)
    return std::snprintf(why, len, "ld.lld cannot run again in this process"), CC_FAIL;
  llvm::SmallVector<const char *, 64> args{"ld.lld"};
  args.append(job.getArguments().begin(), job.getArguments().end());
  llvm::CrashRecoveryContext::Enable();
  lld::Result r = lld::lldMain(args, llvm::outs(), llvm::errs(),
                               {{lld::Gnu, &lld::elf::link}});
  llvm::CrashRecoveryContext::Disable();
  lld_can_run = r.canRunAgain;
  if (r.retCode)
    return std::snprintf(why, len, "ld.lld ended with %d", r.retCode), CC_FAIL;
  return CC_PASS;
}

} // namespace

extern "C" int cc_test_drive(const char *clang, int argc, const char *const *args,
                             char *why, size_t len) {
  llvm::InitializeAllTargetInfos();
  llvm::InitializeAllTargetMCs();
  llvm::InitializeAllAsmPrinters();
  llvm::InitializeAllAsmParsers();
  clang::DiagnosticOptions opts;
  clang::TextDiagnosticPrinter printer(llvm::errs(), opts);
  clang::DiagnosticsEngine diags(llvm::makeIntrusiveRefCnt<clang::DiagnosticIDs>(),
                                 opts, &printer, false);
  clang::driver::Driver driver(clang, llvm::sys::getDefaultTargetTriple(), diags);
  driver.CC1Main = cc1;
  llvm::SmallVector<const char *, 32> argv{clang};
  argv.append(args, args + argc);
  std::unique_ptr<clang::driver::Compilation> c(driver.BuildCompilation(argv));
  if (!c || c->containsError() || diags.hasErrorOccurred())
    return std::snprintf(why, len, "the driver refused the command"), CC_FAIL;
  for (clang::driver::Command &job : c->getJobs()) {
    llvm::StringRef first = job.getArguments().empty() ? "" : job.getArguments()[0];
    if (!job.getCreator().isLinkJob() && first != "-cc1")
      return std::snprintf(why, len, "%s would start a child, which NONOS refuses here",
                           job.getCreator().getName()),
             CC_FAIL;
    job.InProcess = true;
  }
  for (const clang::driver::Command &job : c->getJobs()) {
    if (job.getCreator().isLinkJob()) {
      if (link(job, why, len))
        return CC_FAIL;
      continue;
    }
    std::string message;
    bool failed = false;
    int rc = job.Execute({}, &message, &failed);
    if (rc || failed)
      return std::snprintf(why, len, "%s ended with %d%s%s", job.getCreator().getName(), rc,
                           message.empty() ? "" : ": ", message.c_str()),
             CC_FAIL;
  }
  return CC_PASS;
}
