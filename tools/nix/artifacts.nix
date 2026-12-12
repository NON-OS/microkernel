# The reproducible artifacts of one configured build, in one tree, with the
# manifest that names every file by hash. This tree is the boundary: two
# builds of one commit and one nonos.toml, on any machine, give the same bytes
# here. What the seal adds (enrollment, signatures) lies outside it.
#
#   nonos-build.json      what was built: the resolved configuration, the
#                         kernel features, the toolchain, and the sha256 of
#                         every file below
#   kernel/nonos-kernel   the kernel ELF, before signing, once the tree holds
#                         the trust set of every capsule it embeds
#   bootloader/           BOOTX64 before enrollment and Secure Boot signing,
#                         once the tree holds the kernel public keys
#   capsules/<slug>/      every capsule ELF the trust set enrolls: the release
#                         set, or the carried set of an image that is not one
#   firmware/mediatek/    the firmware package, beside the image and never in
#                         it: linux-firmware pinned files and their licence,
#                         for EFI/nonos/firmware/mediatek on the boot medium
#   linux/                the Linux userland and its data files
#   zoneinfo/             the native time zone rules and leap seconds
#   nonos.cdx.json        the software bill of materials
{ pkgs, lib, pins, capsules, userland, image, sbom }:
cfg:
let
  kernel = image.kernel cfg;
  loader = image.bootloader cfg;
  firmware = import ./firmware.nix { inherit pkgs lib; };
  loaderNote = "not built: the loader compiles in the kernel's public keys and root, and the tree "
    + "has none until the first seal is committed (tools/nix/README.md, Seal)";
  kernelReady = image.kernelReady cfg;
  kernelNote = "not built: the kernel embeds the certificate, manifest and trailer of every capsule it "
    + "ships, and the tree has none for ${lib.concatStringsSep ", " (image.unsealed cfg)} until "
    + "the next seal is committed (tools/nix/README.md, Seal)";
  config = builtins.toJSON {
    inherit (cfg) profile about smp install loader rollback_index store features name installer network release taken_out;
    enabled = builtins.filter (f: lib.hasPrefix "nonos-capsule-" f || lib.hasPrefix "microkernel-" f || f == "nonos-smp") cfg.enabled;
    toolchain = {
      rust = pins.rust.version;
      zig = "0.16.0";
      cmake = pins.cmake.version;
      clang = pins.llvm.clang-unwrapped.version;
    };
    kernel = if kernelReady then "built" else kernelNote;
    bootloader = if image.loaderReady then "built" else loaderNote;
    epoch = image.epoch;
    commit = image.rev;
    zoneinfo = pins.zoneinfo.provenance;
  };
  # The per-host facts: each toolchain by its store path, whose hash covers
  # every input it was built from. These sit beside `config`, not inside it,
  # because they are the one thing that legitimately differs between two
  # machines building the same commit, and the reproducibility compare treats
  # `config` as a build input while ignoring everything else. The toolchain
  # VERSIONS stay in `config` and are still compared; only the store paths move
  # out. Named, not depended on: the artifacts do not carry them.
  host = builtins.toJSON {
    toolchain_paths = lib.mapAttrs (_: p: builtins.unsafeDiscardStringContext (toString p)) {
      rust = pins.rust;
      rust_uefi = pins.rustUefi;
      zig = userland.zig;
      cmake = pins.cmake;
      clang = pins.llvm.clang-unwrapped;
    };
  };
in
pkgs.runCommand "nonos-${cfg.name}" {
  inherit config host;
  passAsFile = [ "config" "host" ];
  nativeBuildInputs = [ pins.python ];
  # An image that is not a release passes its carried set on to the seal
  # (image.nix, ADR 0007): the link farm and its dev_only slugs.
  passthru = { inherit kernel loader cfg; } // lib.optionalAttrs (!cfg.release) {
    devCapsules = image.devCapsules cfg;
    devCapsuleSlugs = map (e: e.slug) (builtins.filter (e: e.dev_only) (image.devCarried cfg));
  };
} ''
  mkdir -p $out/kernel $out/bootloader $out/capsules $out/linux $out/firmware/mediatek
  cp ${firmware}/* $out/firmware/mediatek/
  ${if kernelReady then "cp ${kernel}/nonos-kernel $out/kernel/" else "echo ${lib.escapeShellArg kernelNote} > $out/kernel/README"}
  ${if image.loaderReady then "cp ${loader}/nonos_boot.efi $out/bootloader/" else "echo ${lib.escapeShellArg loaderNote} > $out/bootloader/README"}
  ${lib.concatMapStrings (e: ''
    mkdir -p $out/capsules/${e.slug}
    cp ${(image.capsuleSet cfg).${e.slug}}/${e.bin} $out/capsules/${e.slug}/${e.bin}
  '') (if cfg.release then builtins.filter (e: !e.dev_only) capsules.catalogue else image.devCarried cfg)}
  # -r: a program can carry its own data directory (Tcl script library).
  cp -rL ${userland.all}/* $out/linux/
  mkdir -p $out/zoneinfo
  test "$(head -n 1 ${pins.zoneinfo.directory}/tzdata.zi)" = "# version ${pins.zoneinfo.provenance.version}"
  cp ${pins.zoneinfo.directory}/{tzdata.zi,leap-seconds.list} $out/zoneinfo/
  cp ${sbom} $out/nonos.cdx.json
  cp ${./capsules.json} $out/capsules/catalogue.json
  python3 ${./manifest.py} $out $configPath --host $hostPath > $out/nonos-build.json
''
