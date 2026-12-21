# nonos_java: OpenJDK HotSpot on the NONOS C library

The recipe for OpenJDK 25.0.5+8 (`tools/nonos_java/pins.py`) as a static
JDK for NONOS on x86_64: HotSpot, the Zero variant, and the native
libraries of ten modules, compiled by `nonos-cc` and `nonos-c++` against the
NONOS C library (`userland/nonos_musl`) and C++ runtime
(`userland/nonos_libcxx`), and linked with the launcher into one static
PIE, `bin/java`, beside a runtime image of the classes. NONOS has no shared
libraries and no dynamic loader, so there is no `libjvm.so`, no
`libjava.so` and no `dlopen` of either: the program is the runtime.

What this directory holds and what has been done with it:

- Checked on a Linux host without building the JDK (`test/host.sh`): the
  pins, the unpack, the zlib placement, the patch series applied with no
  fuzz to the pinned source, the jtreg tier 1 list, the symbol lookup of
  patch 0003 in a static PIE, `check-native.sh` on a made build tree,
  libffi built by `nonos-cc`, the commit of patch 0004 over the NONOS C
  library, the default options read from a runtime image, and the HotSpot
  files of patches 0010 and 0011 parsed for Zero, with the parts of patch
  0011 that run outside a VM checked.
- Not built from this tree. The JDK build is long (HotSpot alone is over a
  thousand C++ files) and is made on the build runner with `build.sh`.
- Not run on NONOS. The Zero VM writes no machine code and takes no fault
  on purpose (see
  [what the Zero VM does instead](docs/zero.md#what-the-zero-vm-does-instead));
  that it starts is a prediction until the booted run of `test/java-test.steps`.

The installed size of the JDK (`bin/java` and the runtime image of the
classes) is not recorded: it is to be measured on the first build from
this tree.

## Parts

- [Building, and what is built](docs/building.md)
- [The patches, the Linux calls made by number, and the checks](docs/patches.md)
- [The booted run, and what the Zero VM does and cannot do](docs/zero.md)
- [What NONOS does not answer, and the stages after this one](docs/gaps.md)
