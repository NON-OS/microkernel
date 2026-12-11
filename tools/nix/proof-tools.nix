# The proof toolchains, pinned by hash, so the extraction and Lean jobs run in
# `nix develop` with nothing installed by hand: Charon and Aeneas as the
# verify workflow fetches them (.github/workflows/verify.yml), the Rust nightly
# Charon is built against, and both Lean releases the lean-toolchain files pin
# (docs/build/reproduce-the-proofs.md). The tools ship only for x86_64 Linux,
# so on any other host the list is empty.
{ pkgs, lib }:
let
  release = repo: tag: file: hash: pkgs.fetchurl {
    url = "https://github.com/${repo}/releases/download/${tag}/${file}";
    inherit hash;
  };

  # The rust-toolchain file of the nightly Charon names, with the compiler
  # internals its driver links against (librustc_driver) and the standard
  # library source it builds a sysroot with full MIR from.
  charonRust = pkgs.rust-bin.nightly."2026-06-01".minimal.override {
    extensions = [ "rustc-dev" "llvm-tools-preview" "rust-src" "miri" ];
  };

  # charon finds charon-driver beside itself, and with
  # CHARON_TOOLCHAIN_IS_IN_PATH runs the Rust on PATH instead of rustup, so
  # the wrapper puts the nightly first for charon alone.
  charon = pkgs.stdenv.mkDerivation {
    pname = "charon";
    version = "nightly-2026.07.02";
    src = release "AeneasVerif/charon" "nightly-2026.07.02" "charon-linux-x86_64.tar.gz"
      "sha256-WBpjxwvxZ5C/kgMDLnVO/wd8ewbo7zeYMaoQzamEpT8=";
    sourceRoot = ".";
    nativeBuildInputs = [ pkgs.autoPatchelfHook pkgs.makeWrapper ];
    buildInputs = [ charonRust pkgs.stdenv.cc.cc.lib ];
    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
      install -Dm755 -t $out/libexec/charon charon charon-driver
      makeWrapper $out/libexec/charon/charon $out/bin/charon \
        --prefix PATH : ${charonRust}/bin --set CHARON_TOOLCHAIN_IS_IN_PATH 1
    '';
  };

  # Statically linked; the Lean library it pairs with is the lakefile
  # require at the same commit, 45061fa.
  aeneas = pkgs.stdenv.mkDerivation {
    pname = "aeneas";
    version = "nightly-2026.07.06-45061fa";
    src = release "AeneasVerif/aeneas" "nightly-2026.07.06-45061fa" "aeneas-linux-x86_64.tar.gz"
      "sha256-t7PIf2TkOSD2zUDSe7v3NLKSBPcnqPWxL7iNC6cVGE4=";
    sourceRoot = ".";
    dontConfigure = true;
    dontBuild = true;
    dontFixup = true;
    installPhase = "install -Dm755 -t $out/bin aeneas";
  };

  lean = version: hash: pkgs.stdenv.mkDerivation {
    pname = "lean4";
    inherit version;
    src = release "leanprover/lean4" "v${version}" "lean-${version}-linux.tar.zst" hash;
    nativeBuildInputs = [ pkgs.autoPatchelfHook pkgs.zstd ];
    buildInputs = [ pkgs.stdenv.cc.cc.lib pkgs.zlib ];
    dontConfigure = true;
    dontBuild = true;
    installPhase = "mkdir -p $out && cp -a . $out";
  };

  # Each lean-toolchain file in the tree, to the release it names.
  leans = {
    "leanprover/lean4:v4.15.0" = lean "4.15.0" "sha256-r3GiVpqfaDN94kNIKbMAjNjjLENunLa9jISiwro1hck=";
    "leanprover/lean4:v4.30.0-rc2" = lean "4.30.0-rc2" "sha256-W1FiXxVPChOze9iS8dlfeen9W58NCVtBJiFe4ryNvoY=";
  };

  # What elan does for these commands: the nearest lean-toolchain file from
  # the working directory up picks the release. A file naming a release not
  # pinned here is refused rather than met with another version.
  pick = tool: pkgs.writeShellScriptBin tool ''
    d=$PWD
    while [ "$d" != / ] && [ ! -f "$d/lean-toolchain" ]; do d=$(dirname "$d"); done
    want=
    [ -f "$d/lean-toolchain" ] && want=$(tr -d ' \r\n' < "$d/lean-toolchain")
    case "$want" in
    ${lib.concatStrings (lib.mapAttrsToList (name: drv: ''
      ${lib.escapeShellArg name}) exec ${drv}/bin/${tool} "$@" ;;
    '') leans)}
      *) echo "${tool}: no pinned Lean for '$want' (the lean-toolchain file above $PWD; tools/nix/proof-tools.nix)" >&2; exit 1 ;;
    esac
  '';
in
lib.optionals (pkgs.stdenv.hostPlatform.system == "x86_64-linux")
  ([ charon aeneas pkgs.curl ] ++ map pick [ "lean" "lake" "leanc" ])
