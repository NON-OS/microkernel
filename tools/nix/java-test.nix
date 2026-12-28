# The upstream build of java-test (userland/capsule_java_test), which
# capsules.nix imports: the C library and libc++, the JDK on them
# (userland/nonos_java/build.sh: the Zero VM, kept only once check-native.sh
# holds it), kotlin-test, then the static launcher linked again with the
# main of the runner and the pack it places (userland/nonos_java/suite/build.sh). The boot JDK and kotlinc run on the
# build machine alone, the boot JDK with its loader set by autoPatchelf;
# no byte of either goes into the program.
{ pkgs, pins, src, linuxBuiltins, llvmProjectTarball, phpZlibTarball }:
let
  # OpenJDK 25.0.5 as Debian packs it, the boot JDK 25.0.2 that compiles its
  # Java code and links its images, zlib and libffi for it, and the Kotlin
  # 2.5.0 compiler: the files tools/nonos_java/pins.py and
  # tools/nonos_kotlin/pins.py pin and check.
  openjdkTarball = pkgs.fetchurl {
    url = "https://deb.debian.org/debian/pool/main/o/openjdk-25/openjdk-25_25.0.5+8.orig.tar.xz";
    sha256 = "bacc6c3e249011cbb759e90af568b647b1c4ae1581f6248974f53e5a549ed7a7";
  };
  bootJdkTarball = pkgs.fetchurl {
    url = "https://download.java.net/java/GA/jdk25.0.2/b1e0dfa218384cb9959bdcb897162d4e/10/GPL/openjdk-25.0.2_linux-x64_bin.tar.gz";
    sha256 = "555ce0821e4fe175ea50d54518cd6fbece9663c1998de529bc6ce429534457df";
  };
  javaLibffiTarball = pkgs.fetchurl {
    url = "https://github.com/libffi/libffi/releases/download/v3.5.2/libffi-3.5.2.tar.gz";
    sha256 = "f3a3082a23b37c293a4fcd1053147b371f2ff91fa7ea1b2a52e335676bac82dc";
  };
  kotlinZip = pkgs.fetchurl {
    url = "https://github.com/JetBrains/kotlin/releases/download/v2.5.0/kotlin-compiler-2.5.0.zip";
    sha256 = "eed3e0c994d7588d27f74e80c5623a97118006d78ed2c5bb756af97903815a27";
  };
in
pkgs.stdenv.mkDerivation {
  name = "nonos-upstream-java-test";
  src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_libcxx" "userland/nonos_java" "userland/nonos_kotlin"
    "userland/nonos_ruby/suite/unpack.h" "userland/test_region" "tools/nonos_java" "tools/nonos_kotlin" "tools/nonos_ruby"
    "tools/nonos_rust_musl" "tools/nonos-native-check" "tools/nonos_native_check" ];
  nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils pins.cmake pkgs.ninja
    pkgs.gnumake pins.python pkgs.autoconf pkgs.zip pkgs.unzip pkgs.file pkgs.which pkgs.cpio pkgs.autoPatchelfHook ];
  buildInputs = [ pkgs.zlib pkgs.stdenv.cc.cc.lib ];
  autoPatchelfIgnoreMissingDeps = [ "*" ];
  dontConfigure = true;
  dontFixup = true;
  buildPhase = ''
    export HOME=$TMPDIR NONOS_SRC_CACHE=$TMPDIR/dl
    MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
    export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
    mkdir -p $TMPDIR/dl && ln -s ${llvmProjectTarball} $TMPDIR/dl/llvm-project-21.1.8.src.tar.xz
    LLVM_DL=$TMPDIR/dl NONOS_SYSROOT=$TMPDIR/musl/sysroot bash userland/nonos_libcxx/build.sh $TMPDIR/cxx x86_64
    ln -s ${openjdkTarball} $TMPDIR/dl/openjdk-25_25.0.5+8.orig.tar.xz
    ln -s ${bootJdkTarball} $TMPDIR/dl/openjdk-25.0.2_linux-x64_bin.tar.gz
    ln -s ${phpZlibTarball} $TMPDIR/dl/zlib-1.3.1.tar.gz
    ln -s ${javaLibffiTarball} $TMPDIR/dl/libffi-3.5.2.tar.gz
    ln -s ${kotlinZip} $TMPDIR/dl/kotlin-compiler-2.5.0.zip
    boot=$(cd tools && python3 -m nonos_java bootjdk $TMPDIR/java/bootjdk)
    autoPatchelf $boot
    NONOS_MUSL=$TMPDIR/musl NONOS_LIBCXX=$TMPDIR/cxx NONOS_BUILD_CC=${pkgs.clang}/bin/clang \
      NONOS_BUILD_CXX=${pkgs.clang}/bin/clang++ bash userland/nonos_java/build.sh $TMPDIR/java
    NONOS_BOOT_JDK=$boot bash userland/nonos_kotlin/build.sh $TMPDIR/kotlin
    NONOS_MUSL=$TMPDIR/musl NONOS_KOTLIN_IMAGE=$TMPDIR/kotlin/image bash userland/nonos_java/suite/build.sh $TMPDIR/java
  '';
  installPhase = ''
    install -D -m 0755 $TMPDIR/java/bin/java-test $out/bin/java-test
    install -D -m 0644 $TMPDIR/java/share/java-test.pack $out/share/java-test.pack
  '';
}
