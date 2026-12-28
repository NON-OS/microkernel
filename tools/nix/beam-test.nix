# The upstream builds of the two test tools on the BEAM of NONOS, which
# capsules.nix imports: erlang-test (userland/capsule_erlang_test) and
# elixir-test (userland/capsule_elixir_test). Each makes the C library, the
# Erlang of the build machine over the stock musl (userland/nonos_erlang/
# host.sh, whose erlc and escript the cross build, the suites and the
# compile of Elixir need), then the NONOS emulator with nonos-cc
# (userland/nonos_erlang/build.sh keeps it only once nonos-native-check
# holds every object and the program), then its program linked in that
# build. Every step that reads NONOS_SRC_CACHE is given the cache the
# fetches below fill: a Nix build has no network.
{ pkgs, lib, pins, src, linuxBuiltins }:
let
  # Erlang/OTP 28.5, otp_src_28.5.0.10, the tarball
  # tools/nonos_erlang/source.py pins and checks against the SHA256.txt of
  # its release page.
  erlangName = "otp_src_28.5.0.10";
  erlangTarball = pkgs.fetchurl {
    url = "https://github.com/erlang/otp/releases/download/OTP-${lib.removePrefix "otp_src_" erlangName}/${erlangName}.tar.gz";
    sha256 = "b90f92a1be8a55b0c8ce02080ca76350214513817ee9f83e20a5a4c7f03bfe39";
  };
  # Elixir 1.20.5, the archive of its tag tools/nonos_elixir/pins.py pins,
  # from the places pins.py tries in turn and in the same order: a place
  # that gives other bytes stops the fetch, it is not passed over.
  elixirName = "elixir-1.20.5";
  elixirTarball = pkgs.fetchurl {
    urls = [ "https://distfiles.gentoo.org/distfiles/c0/elixir-1.20.5.tar.gz"
      "https://github.com/elixir-lang/elixir/archive/refs/tags/v1.20.5.tar.gz" ];
    sha256 = "3d99f2e129418800817e0e5a3ce4812c34537a32d50e37578189e90c79de7062";
  };
  # The C library and the Erlang tarball in the cache, the shell of both
  # builds.
  start = ''
    export HOME=$TMPDIR
    MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
    export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a MUSL_TARBALL=${pkgs.musl.src}
    mkdir -p $TMPDIR/dl && ln -s ${erlangTarball} $TMPDIR/dl/${erlangName}.tar.gz
  '';
  paths = [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_erlang" "userland/nonos_lua/test/host-musl.sh"
    "userland/nonos_ruby/suite/unpack.h" "tools/nonos_erlang" "tools/nonos_ruby" "tools/nonos_rust_musl"
    "tools/nonos-native-check" "tools/nonos_native_check" ];
  nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake pkgs.perl
    pins.python ];
in
{
  # The BEAM emulator with kernel, stdlib, compiler and chosen OTP test
  # suites carried inside, on the NONOS C library.
  erlang-test = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-erlang-test";
    src = src.recipe paths;
    inherit nativeBuildInputs;
    dontConfigure = true;
    dontFixup = true;
    buildPhase = start + ''
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl HOST=$TMPDIR/erlang-host \
        JOBS=$NIX_BUILD_CORES bash userland/nonos_erlang/build.sh $TMPDIR/erlang
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl HOST=$TMPDIR/erlang-host bash userland/nonos_erlang/suite/build.sh $TMPDIR/erlang
    '';
    installPhase = "install -D -m 0755 $TMPDIR/erlang/bin/erlang-test $out/bin/erlang-test";
  };

  # The same emulator with the applications of Elixir, compiled by the
  # Erlang of the build machine, and the ExUnit test files of
  # lib/elixir/test/elixir carried inside.
  elixir-test = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-elixir-test";
    src = src.recipe (paths ++ [ "userland/nonos_elixir" "tools/nonos_elixir" ]);
    inherit nativeBuildInputs;
    dontConfigure = true;
    dontFixup = true;
    buildPhase = start + ''
      ln -s ${elixirTarball} $TMPDIR/dl/${elixirName}.tar.gz
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl HOST=$TMPDIR/erlang-host \
        JOBS=$NIX_BUILD_CORES bash userland/nonos_erlang/build.sh $TMPDIR/elixir/erlang
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl HOST=$TMPDIR/erlang-host bash userland/nonos_elixir/suite/build.sh $TMPDIR/elixir
    '';
    installPhase = "install -D -m 0755 $TMPDIR/elixir/bin/elixir-test $out/bin/elixir-test";
  };
}
