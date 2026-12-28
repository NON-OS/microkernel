# The build of the Dart runtime for x86_64-nonos-user and of dart-hello
# (userland/nonos_dart), which capsules.nix imports: the C library and
# libc++, then the sdk tree laid out from tools/nix/dart-sources.json (the
# sdk at the tag and each repository of DEPS the runtime reads, each held to
# its Nix tree hash), built by its gn files with gn and ninja of nixpkgs and
# the toolchain of the tree, and hello.dart compiled ahead by gen_snapshot of
# the pinned SDK zip and linked into one static program
# (userland/nonos_dart/build.sh), kept only once nonos-native-check holds it
# and its snapshot is of the release of the runtime. The SDK runs on the
# build machine alone; what goes into the program is the snapshot it writes.
{ pkgs, lib, pins, src, linuxBuiltins, llvmProjectTarball }:
let
  dart = lib.importJSON ./dart-sources.json;
  trees = lib.mapAttrsToList (rev: p: {
    inherit (p) path;
    tree = pkgs.fetchgit { inherit (p) url hash; inherit rev; };
  }) dart.sources;
  sdkZip = pkgs.fetchurl { inherit (dart.sdk_zip) url sha256; };
  deps = lib.filter (t: t.path != ".") trees;
  sdk = lib.findFirst (t: t.path == ".") (throw "dart-sources.json: no sdk") trees;
in
assert lib.assertMsg (dart.release.version == "3.14.3") "dart-runtime: the pin is ${dart.release.version}, the build knows 3.14.3";
pkgs.stdenv.mkDerivation {
  name = "nonos-upstream-dart-hello";
  src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_libcxx" "userland/nonos_dart" "tools/nonos_dart"
    "tools/nix/dart-sources.json" "tools/nonos-native-check" "tools/nonos_native_check" ];
  nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pins.cmake pkgs.ninja pkgs.gn
    pkgs.gnumake pins.python pkgs.git pkgs.autoPatchelfHook ];
  # The SDK binaries run here are linked against glibc: autoPatchelf gives
  # them the loader and libraries of the store (as java-test.nix does).
  buildInputs = [ pkgs.stdenv.cc.cc.lib ];
  dontConfigure = true;
  dontFixup = true;
  buildPhase = ''
    export HOME=$TMPDIR
    MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
    export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
    mkdir -p $TMPDIR/dl && ln -s ${llvmProjectTarball} $TMPDIR/dl/llvm-project-21.1.8.src.tar.xz
    LLVM_DL=$TMPDIR/dl NONOS_SYSROOT=$TMPDIR/musl/sysroot bash userland/nonos_libcxx/build.sh $TMPDIR/cxx x86_64
    cp -R ${sdk.tree} $TMPDIR/sdk && chmod -R u+w $TMPDIR/sdk
    ${lib.concatMapStrings (t: ''
      mkdir -p $TMPDIR/sdk/${t.path} && cp -R ${t.tree}/. $TMPDIR/sdk/${t.path}/
    '') deps}
    chmod -R u+w $TMPDIR/sdk
    dartsdk=$(cd tools && python3 -m nonos_dart sdk $TMPDIR/dart --from ${sdkZip} --work $TMPDIR/dl)
    autoPatchelf $dartsdk
    NONOS_DART_SRC=$TMPDIR/sdk NONOS_DART_SDK=$dartsdk NONOS_MUSL=$TMPDIR/musl \
      NONOS_LIBCXX=$TMPDIR/cxx JOBS=$NIX_BUILD_CORES bash userland/nonos_dart/build.sh $TMPDIR/dart
  '';
  installPhase = ''
    install -D -m 0755 $TMPDIR/dart/bin/dart-hello $out/bin/dart-hello
    install -D -m 0755 $TMPDIR/dart/bin/dartaotruntime $out/bin/dartaotruntime
  '';
}
