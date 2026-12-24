# The body of the flake, one system at a time. Each file here does one job; this one
# wires them together.
{ self, nixpkgs, rust-overlay, starks, system }:
let
  pkgs = import nixpkgs {
    inherit system;
    overlays = [ rust-overlay.overlays.default ];
  };
  inherit (pkgs) lib;

  pins = import ./pins.nix { inherit pkgs lib self; };
  src = import ./src.nix { inherit lib; };
  cargo = import ./vendor.nix { inherit pkgs lib self starks; rust = pins.rust; };
  rustBuild = import ./rustbuild.nix { inherit pkgs lib pins cargo; };
  userland = import ./userland.nix { inherit pkgs lib pins src cargo; };
  periodic = import ./periodic.nix { inherit pins rustBuild starks; };
  capsules = import ./capsules.nix {
    inherit pkgs lib pins rustBuild src periodic;
    linuxUserland = userland.all;
    busybox = userland.busybox;
    packageMirror = config.file.linux_packages or "";
    debMirror = config.file.linux_debian or "";
    goStdSpec = (config.file.store or { }).go_std or 1;
    libcxxTestPart = (config.file.store or { }).libcxx_test or "std/containers";
  };
  # The release set: every catalogue capsule except the development-only ones.
  # nsh.front takes its host identity from files that are never committed, so a
  # release build cannot compile it, and the seal never enrols a dev_only one.
  releaseCapsules = lib.filterAttrs (n: _: !(devOnlySlugs ? ${n})) capsules.bySlug;
  devOnlySlugs = lib.listToAttrs (map (e: lib.nameValuePair e.slug true) (builtins.filter (e: e.dev_only) capsules.catalogue));
  image = import ./image.nix { inherit pkgs lib pins rustBuild src capsules self; };
  config = import ./config.nix { inherit lib; root = src.root; };

  # Every lock file a build in this flake reads, for the bill of materials,
  # and the lock of the DarkFi app: tools/nix/sources/darkfi-app-build.sh
  # builds it outside the flake, but its crates ship as pinned market content.
  lockFiles =
    let
      k = src.root;
    in
    [ (k + "/Cargo.lock") (k + "/nonos-bootloader/Cargo.lock") cargo.rustSrcLock ./locks/ripgrep-14.1.1.Cargo.lock ./locks/ripgrep-15.2.0.Cargo.lock ./locks/fd-find-10.5.0.Cargo.lock ./locks/darkfi-app-0.5.0.Cargo.lock ]
    ++ map (e: k + "/${e.dir}/Cargo.lock") (builtins.filter (e: e.prebuilt == "") capsules.catalogue)
    ++ map (t: k + "/userland/upstream-src/${t}/Cargo.lock") [ "sd-1.0.0" "tokio-smoke" "grex" "dotenv-linter" "pastel" "jsonxf" "tokei" "huniq" "csview" ]
    ++ map (d: k + "/${d}/Cargo.lock") [ "toolchain/nonos-rt" "nonos-sign" "nonos-stark-enroll" "nonos-bootloader/tools/embed-trailer" "nonos-bootloader/tools/sign-kernel" "nonos-mk" "tools/nonos-pack" "nonos-verify" "nonos-proof-verify" "nonos-proof-verify/wasm" "userland/nonos_receipt" "nonos-apple-stage1" ];

  # The same locks, one repository-relative path a line: the advisory scan
  # (nonos-verify supply-chain) reads every one of them, so what the bill of
  # materials lists and what the scan checks cannot drift apart.
  lockFileList = pkgs.writeText "nonos-lock-files.txt"
    (lib.concatMapStrings (f: lib.removePrefix (toString src.root + "/") (toString f) + "\n") lockFiles);

  # The bill of materials also lists the crates of the lock of NON-OS/STARKs,
  # which the prover a capsule embeds is vendored from (periodic.nix); that
  # lock is in the flake input, outside the tree, so the advisory scan, which
  # reads tree paths, does not take it from lockFileList.
  sbom = import ./sbom.nix {
    inherit pkgs lib pins userland capsules self;
    inherit (cargo) gitTree;
    lockFiles = lockFiles ++ [ (starks + "/Cargo.lock") ];
  };
  artifacts = import ./artifacts.nix { inherit pkgs lib pins capsules userland image sbom; };

  # One build, configured: nonos.toml as written, and each profile with the
  # rest of nonos.toml unchanged, for the lanes that build more than one.
  configured = config.resolve config.file;
  profile = p: config.resolve (config.file // { profile = p; });

  hostTools = pkgs.symlinkJoin {
    name = "nonos-host-tools";
    paths = builtins.attrValues image.hostTools;
  };

  shell = import ./shell.nix { inherit pkgs lib pins userland capsules; };
  checks = import ./checks.nix {
    inherit pkgs lib pins cargo rustBuild src capsules config image self starks periodic artifacts sbom;
    busybox = userland.busybox;
  };
  apps = import ./apps.nix { inherit pkgs lib hostTools shell; };
in
{
  packages = {
    default = artifacts configured;
  }
  // lib.genAttrs (builtins.attrNames config.profiles) (p: artifacts (profile p))
  # The development twin of each profile, for a test boot without the prover.
  // lib.listToAttrs (map (p: lib.nameValuePair "${p}-dev" (artifacts (config.resolve (config.file // { profile = p; dev = true; }))))
    (builtins.filter (p: p != "dev") (builtins.attrNames config.profiles)))
  // {

    kernel = image.kernel configured;
    # The kernel with its capsule pieces linked, not compiled in
    # (nonos-capsule-blobs, off by default), and the test that one left out
    # fails the link naming it.
    kernel-blobs = image.kernelBlobs configured;
    # The whole configured image with that kernel, for the boot that has to
    # pass before the feature is on by default.
    default-blobs = artifacts (configured // { capsuleBlobs = true; });
    kernel-blobs-drop-test = image.kernelBlobsDropTest configured;
    bootloader = image.bootloader configured;
    capsules = pkgs.linkFarm "nonos-capsules" (lib.mapAttrsToList (n: v: { name = n; path = v; }) releaseCapsules);
    # bySlugDev whole, for the make lanes; a seal builds devCapsules (image.nix).
    capsules-dev = pkgs.linkFarm "nonos-capsules-dev" (lib.mapAttrsToList (n: v: { name = n; path = v; }) capsules.bySlugDev);
    linux-userland = userland.all;
    busybox = userland.busybox;
    # The STARK verifier for a web page, nox_verify_wasm from NON-OS/STARKs at
    # the commit flake.lock pins: the gates' own verifier, so the verify page,
    # the browser and the boot check the same way.
    verifier-wasm = rustBuild {
      name = "nox-verify-wasm";
      src = starks;
      lockFiles = [ (starks + "/Cargo.lock") ];
      rust = pins.rustShell;
      cc = false;
      script = ''
        cargo build --frozen --release -p nox_verify_wasm --target wasm32-unknown-unknown
        mkdir -p $out
        cp target/wasm32-unknown-unknown/release/nox_verify_wasm.wasm $out/verifier.wasm
        cp nox_verify_wasm/js/*.mjs $out/
      '';
    };
    # The page of the proof verifier: nonos-proof-verify compiled to wasm, beside
    # the page that runs it. The module runs the command line of the host tool,
    # so the page and `nonos-proof-verify` answer alike (web/smoke.mjs).
    proof-verify-web = rustBuild {
      name = "nonos-proof-verify-web";
      src = src.crate "nonos-proof-verify/wasm" [ ];
      lockFiles = [ (src.root + "/nonos-proof-verify/wasm/Cargo.lock") ];
      rust = pins.rustShell;
      cc = false;
      script = ''
        cd nonos-proof-verify/wasm
        cargo build --frozen --release --target wasm32-unknown-unknown
        mkdir -p $out
        cp target/wasm32-unknown-unknown/release/nonos_proof_verify_wasm.wasm $out/
        cp ../web/index.html ../web/app.css ../web/app.js ../web/fields.js \
          ../web/view.js ../web/worker.js ../web/npv.mjs $out/
      '';
    };
    # The periodic cache nonos.shield embeds, built and checked by nox_bench
    # at the same commit.
    periodic-cache = periodic;
    profiles = pkgs.writeText "nonos-profiles.txt" config.describe;
    host-tools = hostTools;
    inherit sbom;
    lock-files = lockFileList;

    toolchain = pins.rust;
    rust-nonos-std = capsules.rustStd;
    nonos-rt = capsules.rt;
    nonos-sysroot = capsules.sysroot;
    go-nonos = capsules.goNonos;
    go-std-tests = capsules.goStdTests;
  }
  // capsules.goStdSet.outputs // lib.mapAttrs' (n: v: lib.nameValuePair "capsule-${n}" v) capsules.bySlug
  // lib.mapAttrs' (n: v: lib.nameValuePair "linux-${n}" v) userland.programs
  // lib.mapAttrs' (n: v: lib.nameValuePair "upstream-${n}" v) capsules.upstream
  // lib.mapAttrs' (n: v: lib.nameValuePair "host-${n}" v) image.hostTools
  # U-Boot for QEMU virt, the UEFI that m1n1 hands over to on Apple silicon,
  # which the aarch64 boot lane uboot-userspace cell boots the ESP with.
  # It is aarch64 code on every host, so off aarch64 it is cross compiled.
  # Linux hosts only: the lane runs on Linux, and nothing on macOS boots it.
  // lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
    uboot-qemu-arm64 =
      if pkgs.stdenv.hostPlatform.isAarch64 then pkgs.ubootQemuAarch64
      else pkgs.pkgsCross.aarch64-multiplatform.ubootQemuAarch64;
  }
  # A Linux guest kernel and a musl toolchain: neither evaluates on macOS.
  // lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
    # The llama.cpp side of R4: a Linux KVM guest running the pinned llama.cpp
    # (tools/nonos_tide_ladder/guest.py boots it).
    llama-guest = import ./llama-guest.nix { inherit pkgs lib; inherit (userland) llama; };
    nonos-rust-native = import ./rust-native.nix { inherit pkgs; inherit (capsules) sysroot; };
  };

  inherit checks apps;
  devShells.default = shell;
  # The same shell with the proof toolchains (proof-tools.nix), apart so the
  # build lanes do not fetch Lean and Charon nightly: `nix develop .#proofs
  # -c python3 tools/extraction/regen.py`, and `lake build` in a Lean tree.
  devShells.proofs = shell.overrideAttrs (o: {
    name = "nonos-proofs";
    nativeBuildInputs = o.nativeBuildInputs ++ import ./proof-tools.nix { inherit pkgs lib; };
  });
  formatter = pkgs.nixfmt;
}
