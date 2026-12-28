# The upstream build of swift-embedded-test
# (userland/capsule_swift_embedded_test), which capsules.nix imports: the C
# library, then swift-hello and swift-embedded-test compiled as Embedded
# Swift by the swift-frontend of the nixpkgs of flake.lock with its
# embedded standard library, the tests from the Swift source of the same
# release, linked by nonos-cc (userland/nonos_swift/build.sh), each program
# kept only once nonos-native-check holds it. The compiler runs on the build
# machine alone; what goes into the program is the code of the embedded
# standard library it specialises and its Unicode data tables.
{ pkgs, lib, pins, src, linuxBuiltins }:
let
  swift = pins.swift;
in
assert lib.assertMsg (swift.swiftc.version == "6.2.4" && swift.stdlib.version == "6.2.4")
  "swift-embedded-test: swiftc ${swift.swiftc.version} and stdlib ${swift.stdlib.version}, the pin is 6.2.4";
pkgs.stdenv.mkDerivation {
  name = "nonos-upstream-swift-embedded-test";
  src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_swift" "userland/nonos_perl/suite/place.h"
    "tools/nonos_swift" "tools/nonos-native-check" "tools/nonos_native_check" ];
  nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake pins.python ];
  dontConfigure = true;
  dontFixup = true;
  buildPhase = ''
    export HOME=$TMPDIR
    MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
    export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
    NONOS_SWIFT_FRONTEND=${swift.swiftc}/bin/swift-frontend \
      NONOS_SWIFT_RESOURCE=${swift.stdlib.dev}/lib/swift NONOS_SWIFT_SRC=${swift.swiftc.src} \
      NONOS_MUSL=$TMPDIR/musl bash userland/nonos_swift/build.sh $TMPDIR/swift
  '';
  installPhase = "install -D -m 0755 $TMPDIR/swift/bin/swift-embedded-test $out/bin/swift-embedded-test";
}
