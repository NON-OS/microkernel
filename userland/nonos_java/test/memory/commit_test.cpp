// The commit of patch 0004 (nonosMemory_linux.cpp, as the patch adds it)
// over the mmap and mprotect of the NONOS C library (map.c) and the kernel
// rules of kernel.c, on this host: memory.sh builds and runs it.
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>

#include "nonosMemory_linux.hpp"

extern "C" long __nonos_syscall(long n, long a, long b, long c, long d, long e, long f);

static const size_t P = 4096;
static int failures;

static void expect(bool ok, const char* what) {
  printf("%s %s\n", ok ? "PASS" : "FAIL", what);
  failures += ok ? 0 : 1;
}

static char* map(char* at, size_t pages, int prot) {
  long flags = MAP_PRIVATE | MAP_ANONYMOUS | (at != nullptr ? MAP_FIXED : 0);
  return (char*)__nonos_syscall(SYS_mmap, (long)at, (long)(pages * P), prot, flags, -1, 0);
}

static bool all(const char* p, size_t n, char v) {
  for (size_t i = 0; i < n; i++) {
    if (p[i] != v) return false;
  }
  return true;
}

int main() {
  char* r = map(nullptr, 64, PROT_NONE);
  expect((long)r > 0, "a reservation is mapped PROT_NONE");
  // The commit and uncommit of upstream, a fixed mapping over the
  // reservation, which the C library serves (map.c).
  char* u = r + 40 * P;
  expect(map(u, 8, PROT_READ | PROT_WRITE) == u && all(u, 8 * P, 0), "a fixed mapping over the reservation reads zero");
  memset(u, 0x22, 8 * P);
  expect(map(u, 8, PROT_NONE) == u, "a fixed PROT_NONE mapping over the committed pages");
  expect(map(u, 8, PROT_READ | PROT_WRITE) == u && all(u, 8 * P, 0), "a fixed mapping over those reads zero again");
  expect(nonos_commit_memory(r + 8 * P, 8 * P, P, false) == 0, "a commit inside it");
  memset(r + 8 * P, 0xAA, 8 * P);
  expect(all(r + 8 * P, 8 * P, (char)0xAA), "the committed pages are written");
  // An uncommit keeps [8, 16) as it is; a commit over [4, 24) meets it
  // between two parts of the reservation still PROT_NONE.
  expect(nonos_commit_memory(r + 4 * P, 20 * P, P, false) == 0, "a commit over a kept range and PROT_NONE ones");
  expect(all(r + 4 * P, 20 * P, 0), "every page of it reads zero");
  memset(r + 4 * P, 0x55, 20 * P);
  expect(all(r + 4 * P, 20 * P, 0x55), "every page of it is written");
  expect(nonos_commit_memory(r + 32 * P, 4 * P, P, true) == EINVAL, "a commit for execution is refused EINVAL");
  expect(nonos_commit_memory(r + 32 * P, 4 * P, P, false) == 0, "and the range is still part of the reservation");

  // Two reservations side by side are two PROT_NONE ranges of the C library.
  char* s = map(nullptr, 32, PROT_NONE);
  expect(__nonos_syscall(SYS_munmap, (long)s, (long)(32 * P), 0, 0, 0, 0) == 0, "a range is freed");
  expect(map(s, 16, PROT_NONE) == s && map(s + 16 * P, 16, PROT_NONE) == s + 16 * P,
         "two reservations side by side");
  expect(nonos_commit_memory(s + 8 * P, 16 * P, P, false) == 0, "a commit across the two");
  memset(s + 8 * P, 0x11, 16 * P);
  expect(all(s + 8 * P, 16 * P, 0x11), "every page of it is written");
  printf("%s\n", failures == 0 ? "commit_test: pass" : "commit_test: FAIL");
  return failures == 0 ? 0 : 1;
}
