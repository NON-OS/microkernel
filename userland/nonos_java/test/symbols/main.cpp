/* ProgramSymbols (patch 0003) in a static PIE linked as the Java launcher
 * is (--export-dynamic, --hash-style=both): every exported function and
 * object is found at its own address, a name that is not exported or not
 * there is not found, and the handle is never null. Prints one line for
 * each finding and "symbols: N found as linked" at the end. */
#include <stdio.h>
#include <string.h>
#include "programSymbols_linux.hpp"

extern "C" int JNI_OnLoad_java(void) { return 0x10008; }
extern "C" int ZIP_Open(void) { return 1; }
extern "C" { int nonos_java_counter = 7; }
static int kept_inside(void) { return 2; }

static int bad;
static int found;

static void expect(const char* name, const void* want) {
  const void* got = ProgramSymbols::lookup(name);
  if (got != want) {
    printf("symbols: %s at %p, not %p\n", name, got, want);
    bad = 1;
  } else if (want != nullptr) {
    found++;
  }
}

int main() {
  if (ProgramSymbols::handle() == nullptr) {
    puts("symbols: the handle is null");
    bad = 1;
  }
  expect("JNI_OnLoad_java", (const void*)&JNI_OnLoad_java);
  expect("ZIP_Open", (const void*)&ZIP_Open);
  expect("nonos_java_counter", (const void*)&nonos_java_counter);
  expect("main", (const void*)&main);
  expect("kept_inside", nullptr);
  expect("JNI_OnLoad_nothing", nullptr);
  expect("", nullptr);
  if (kept_inside() != 2 || bad) return 1;
  printf("symbols: %d found as linked, 3 names not exported or absent not found\n", found);
  return 0;
}
