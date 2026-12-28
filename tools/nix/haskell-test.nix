# The upstream build of haskell-test (userland/capsule_haskell_test), which
# capsules.nix imports: the C library, then the GHC cross compiler for it
# (userland/nonos_haskell/build.sh: hadrian built by the pinned static GHC
# of the build machine, the stage 1 compiler, the runtime and the
# libraries, kept only once nonos-native-check holds every object and the
# hello programs), then haskell-test compiled and linked by it
# (userland/nonos_haskell/suite/build.sh). The boot GHC is a static
# program of musl that runs on the build machine alone; no byte of it goes
# into the program. Every step that reads NONOS_SRC_CACHE is given the
# cache the fetches below fill: a Nix build has no network.
{ pkgs, pins, src, linuxBuiltins }:
let
  # GHC 9.10.3, its testsuite, the static GHC 9.8.1 that builds it and the
  # bootstrap sources of hadrian: the files tools/nonos_haskell/pins.py
  # pins and checks.
  ghcSrc = pkgs.fetchurl {
    url = "https://downloads.haskell.org/~ghc/9.10.3/ghc-9.10.3-src.tar.xz";
    sha256 = "d266864b9e0b7b741abe8c9d6a790d7c01c21cf43a1419839119255878ebc59a";
  };
  ghcTestsuite = pkgs.fetchurl {
    url = "https://downloads.haskell.org/~ghc/9.10.3/ghc-9.10.3-testsuite.tar.xz";
    sha256 = "9bba4fbbe56e76f9f0cc1e35f5d01b82018e1e96d37706e4d339ecdd62ff3f80";
  };
  ghcBoot = pkgs.fetchurl {
    url = "https://downloads.haskell.org/~ghc/9.8.1/ghc-9.8.1-x86_64-alpine3_12-linux-static-int_native.tar.xz";
    sha256 = "379d512bb90cd35215097c97114fe62e61333f4e8fe9b68d60a1f824685b2303";
  };
  hadrianSources = pkgs.fetchurl {
    url = "https://downloads.haskell.org/~ghc/9.10.3/hadrian-bootstrap-sources/hadrian-bootstrap-sources-9.8.1.tar.gz";
    sha256 = "eec7233763bc31801fcbc996edc9c1f5abae707c1661deb8b22f0a7c2780b5e9";
  };
in
pkgs.stdenv.mkDerivation {
  name = "nonos-upstream-haskell-test";
  src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_haskell" "userland/nonos_ruby/suite/unpack.h"
    "userland/nonos_perl/suite/place.h" "tools/nonos_haskell" "tools/nonos_ruby" "tools/nonos_rust_musl"
    "tools/nonos-native-check" "tools/nonos_native_check" ];
  nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake pins.python pkgs.xz ];
  dontConfigure = true;
  dontFixup = true;
  buildPhase = ''
    export HOME=$TMPDIR NONOS_SRC_CACHE=$TMPDIR/dl
    MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
    export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
    mkdir -p $TMPDIR/dl
    ln -s ${ghcSrc} $TMPDIR/dl/ghc-9.10.3-src.tar.xz
    ln -s ${ghcTestsuite} $TMPDIR/dl/ghc-9.10.3-testsuite.tar.xz
    ln -s ${ghcBoot} $TMPDIR/dl/ghc-9.8.1-x86_64-alpine3_12-linux-static-int_native.tar.xz
    ln -s ${hadrianSources} $TMPDIR/dl/hadrian-bootstrap-sources-9.8.1.tar.gz
    # The boot compiler and hadrian link programs for the build machine: the
    # wrapped clang does, the unwrapped one on PATH does not. GHC merges
    # objects with GNU ld named by its path (prepare.sh): ld.lld 21 -r
    # writes section symbols on no section.
    NONOS_HOST_CC=${pins.llvm.clang}/bin/clang NONOS_MERGE_LD=${pkgs.binutils-unwrapped}/bin/ld.bfd \
      NONOS_MUSL=$TMPDIR/musl JOBS=$NIX_BUILD_CORES \
      bash userland/nonos_haskell/build.sh $TMPDIR/haskell
    NONOS_MUSL=$TMPDIR/musl bash userland/nonos_haskell/suite/build.sh $TMPDIR/haskell
  '';
  installPhase = "install -D -m 0755 $TMPDIR/haskell/bin/haskell-test $out/bin/haskell-test";
}
