# nonos_java: what NONOS does not answer

This page covers the calls of the JDK that NONOS does not answer, and the
stages that follow this one.

## What NONOS does not answer

Missing, and worked around or degraded:

- `dlopen` and `dlsym`: the static C library answers nothing. Patches 0003
  and 0009 replace every use that reaches the program itself. The JDWP
  agent loads its transport with `dlopen` (`linker_md.c`): not reached.
- `mmap` of a file: private is a copy, shared ENODEV (`map_file.c:62`).
  The image index is read (patch 0006), and the performance counters stay in memory (`vm.options`).
- `AT_EXECFN` and `/proc/self/exe`: the NONOS start code passes neither
  (`userland/nonos_musl/overlay/crt/crt1.c`), so `JAVA_HOME` names the image.
- `/proc` and `/sys`: none. HotSpot reads `/proc/meminfo`, `/proc/cpuinfo`,
  the cgroup files and the transparent huge page settings, and goes on
  without each.
- `fork`, `vfork`, `clone` by number and `execve`: ENOSYS (`sys.c:728`).
  `ProcessBuilder`, jtreg and every tool that starts a second VM need them.
- The ranges the C library keeps, and so serves a fixed mapping over: at
  most 1024 of every protection (`MAP_TABLE_MAX`, `map_table.h:23`). A
  piece that meets a kept range of its reservation and protection end to
  end joins it (`join`, `map_table.c:53`), so the commits of patch 0004,
  upwards or downwards through one reservation, keep it in two or three
  ranges. Once the table is full a new reservation is mapped but not
  recorded (`__nonos_map_add`, `map_table.c:73`): the commit is still
  served, since its `mprotect` goes to the kernel whatever the table
  holds, and a fixed mapping over the reservation is refused.

## Stages after this one

1. The build on the build runner: `build.sh`, then `check-native.sh`.
2. The booted run of `test/java-test.steps` (`userland/capsule_java_test`).
3. Uncommit that gives frames back: a kernel call that turns a mapped
   range back into a reservation in place.
4. The server VM, which needs executable memory: a kernel decision and a
   design before any code, either a call that turns a written mapping into
   an executable one, or a pair of views of the same frames. HotSpot
   already brackets every write to generated code for macOS on aarch64
   (`ThreadWXEnable`), the place that port would start.
5. aarch64: a boot JDK and configure target for `aarch64-unknown-linux-musl`;
   `tools/nonos-native-check` already reads `svc`.
