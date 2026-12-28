# The upstream build of r-test (userland/capsule_r_test), which capsules.nix
# imports: the C library and libc++, then R 4.6.2 for them and r-test
# (userland/nonos_r/build.sh: flang-rt from the source of the pinned flang,
# the six libraries, the host R of the build machine, R as a cross build
# with the port of how it starts a program, the packages with native code
# linked in, each program held to nonos-native-check and to 16 MiB, then
# the pack). The flang and the host R run on the build machine alone; no
# byte of either goes into the program. Every step that reads
# NONOS_SRC_CACHE is given the cache the fetches below fill: a Nix build
# has no network.
{ pkgs, lib, pins, src, linuxBuiltins, llvmProjectTarball }:
let
  # The orig tarball of r-base 4.6.2-2 (no Debian patch), pcre2 and curl
  # as Debian 13 packs them with their patch sets, zlib, xz, bzip2 and
  # OpenSSL: the files tools/nonos_r/pins.py pins and checks.
  rTarball = pkgs.fetchurl {
    url = "https://deb.debian.org/debian/pool/main/r/r-base/r-base_4.6.2.orig.tar.xz";
    sha256 = "558d569edc9eeb96a104347495200c544df5fab3679c1410e4ad358044829644";
  };
  pcre2Tarball = pkgs.fetchurl {
    url = "https://deb.debian.org/debian/pool/main/p/pcre2/pcre2_10.46.orig.tar.gz";
    sha256 = "8d28d7f2c3b970c3a4bf3776bcbb5adfc923183ce74bc8df1ebaad8c1985bd07";
  };
  pcre2Diff = pkgs.fetchurl {
    url = "https://deb.debian.org/debian/pool/main/p/pcre2/pcre2_10.46-1~deb13u3.diff.gz";
    sha256 = "28734c85365f431a4494c2efe2cdb42ed432673f962e421826f3c3b7aa76c4cf";
  };
  curlTarball = pkgs.fetchurl {
    url = "https://deb.debian.org/debian/pool/main/c/curl/curl_8.14.1.orig.tar.gz";
    sha256 = "6766ada7101d292b42b8b15681120acd68effa4a9660935853cf6d61f0d984d4";
  };
  curlDebian = pkgs.fetchurl {
    url = "https://deb.debian.org/debian/pool/main/c/curl/curl_8.14.1-2+deb13u7.debian.tar.xz";
    sha256 = "e0f627ee2b9ae61078b2835edc25c8b94a0b57e180a1bc72dd8636ef260c370b";
  };
  zlibTarball = pkgs.fetchurl {
    url = "https://github.com/madler/zlib/releases/download/v1.3.1/zlib-1.3.1.tar.gz";
    sha256 = "9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23";
  };
  xzTarball = pkgs.fetchurl {
    url = "https://github.com/tukaani-project/xz/releases/download/v5.8.1/xz-5.8.1.tar.gz";
    sha256 = "507825b599356c10dca1cd720c9d0d0c9d5400b9de300af00e4d1ea150795543";
  };
  bzip2Tarball = pkgs.fetchurl {
    url = "https://sourceware.org/pub/bzip2/bzip2-1.0.8.tar.gz";
    sha256 = "ab5a03176ee106d3f0fa90e381da478ddae405918153cca248e682cd0c4a2269";
  };
  opensslTarball = pkgs.fetchurl {
    url = "https://github.com/openssl/openssl/releases/download/openssl-3.5.10/openssl-3.5.10.tar.gz";
    sha256 = "809c73022dfbda5dc7c6c6908cb838d59cbbace61c02f4e6b5cbf0b3c456ca03";
  };
  flang = pins.llvm.flang-unwrapped;
  flangRt = pins.llvm.flang-rt;
in
assert lib.assertMsg (lib.versions.major flang.version == "21" && lib.versions.major flangRt.version == "21")
  "r-test: flang ${flang.version} and flang-rt ${flangRt.version}, the pin is 21";
pkgs.stdenv.mkDerivation {
  name = "nonos-upstream-r-test";
  src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_libcxx" "userland/nonos_r"
    "userland/nonos_ruby/suite/unpack.h" "userland/nonos_perl/suite/place.h" "userland/test_region" "tools/nonos_r"
    "tools/nonos_ruby" "tools/nonos_rust_musl" "tools/nonos-native-check" "tools/nonos_native_check" ];
  nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pins.cmake pkgs.ninja
    pkgs.gnumake pins.python pkgs.perl pkgs.xz pkgs.which pkgs.file pkgs.unzip ];
  dontConfigure = true;
  dontFixup = true;
  buildPhase = ''
    export HOME=$TMPDIR NONOS_SRC_CACHE=$TMPDIR/dl
    MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
    export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
    mkdir -p $TMPDIR/dl && ln -s ${llvmProjectTarball} $TMPDIR/dl/llvm-project-21.1.8.src.tar.xz
    LLVM_DL=$TMPDIR/dl NONOS_SYSROOT=$TMPDIR/musl/sysroot bash userland/nonos_libcxx/build.sh $TMPDIR/cxx x86_64
    ln -s ${rTarball} $TMPDIR/dl/r-base_4.6.2.orig.tar.xz
    ln -s ${pcre2Tarball} $TMPDIR/dl/pcre2_10.46.orig.tar.gz
    ln -s ${pcre2Diff} $TMPDIR/dl/pcre2_10.46-1~deb13u3.diff.gz
    ln -s ${curlTarball} $TMPDIR/dl/curl_8.14.1.orig.tar.gz
    ln -s ${curlDebian} $TMPDIR/dl/curl_8.14.1-2+deb13u7.debian.tar.xz
    ln -s ${zlibTarball} $TMPDIR/dl/zlib-1.3.1.tar.gz
    ln -s ${xzTarball} $TMPDIR/dl/xz-5.8.1.tar.gz
    ln -s ${bzip2Tarball} $TMPDIR/dl/bzip2-1.0.8.tar.gz
    ln -s ${opensslTarball} $TMPDIR/dl/openssl-3.5.10.tar.gz
    export NONOS_FLANG=${flang}/bin/flang NONOS_FLANG_RT_SRC=${flangRt.src}
    export NONOS_FLANG_RT_HOST=${flangRt}/lib/clang/${lib.versions.major flangRt.version}/lib/x86_64-unknown-linux-gnu
    HOST_CC=${pkgs.stdenv.cc}/bin/cc HOST_CXX=${pkgs.stdenv.cc}/bin/c++ NONOS_MUSL=$TMPDIR/musl \
      NONOS_LIBCXX=$TMPDIR/cxx JOBS=$NIX_BUILD_CORES bash userland/nonos_r/build.sh $TMPDIR/r
  '';
  installPhase = ''
    install -D -m 0755 $TMPDIR/r/bin/r-test $out/bin/r-test
    install -D -m 0644 $TMPDIR/r/share/r-test.pack $out/share/r-test.pack
  '';
}
