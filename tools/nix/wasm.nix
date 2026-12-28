# The upstream build of wasm, the WebAssembly runtime
# (userland/nonos_wasm), a development tool capsule, which capsules.nix
# imports: the C library, then wasm3 built by nonos-cc
# (userland/nonos_wasm/build.sh).
{ pkgs, pins, src, linuxBuiltins }:
let
  # wasm3 0.5.0 tag (userland/nonos_wasm): build.sh takes the 31 files
  # sources.sha256 names from it, each held to its sum.
  wasm3Src = pkgs.fetchFromGitHub {
    owner = "wasm3"; repo = "wasm3"; rev = "v0.5.0";
    hash = "sha256-QkXOBJ5luml6VCYLowQKv0K4mI7S2gy7bx5Jc86s/x8=";
  };
in
pkgs.stdenv.mkDerivation {
  name = "nonos-upstream-wasm";
  dontFixup = true;
  src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_wasm" "tools/nonos-native-check" "tools/nonos_native_check" ];
  nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake pkgs.perl pkgs.gnupatch ];
  dontConfigure = true;
  buildPhase = ''
    export HOME=$TMPDIR
    MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
    export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
    WASM3_DIR=${wasm3Src} NONOS_CC=$TMPDIR/musl/nonos-cc bash userland/nonos_wasm/build.sh $TMPDIR/wasm
  '';
  installPhase = "install -D -m 0755 $TMPDIR/wasm/bin/wasm $out/bin/wasm";
}
