# The kernel, the bootloader and the host tools the seal runs.
#
# Each compiled artifact embeds only what the tree holds: the kernel embeds the
# capsule ELFs built here and the trust set committed under nonos-data/trust,
# and the bootloader embeds the kernel root and the kernel public keys
# committed there. Enrollment and signing write those files; the flake reads
# them. So the artifacts are a function of the source, and a sealed release is
# these artifacts plus what the seal added to them.
{ pkgs, lib, pins, rustBuild, src, capsules, self }:
let
  llvm = pins.llvm;

  # The kernel crates and what they name (tools/nix/inputs.py), its target,
  # and the script that lists its unenforced controls into the output.
  kernelExtras = [
    "x86_64-nonos.json"
    "scripts/check_sealed_caps.py"
    "tools/nix/capsules.json"
    "tools/nix/capsules-dev.json"
    "scripts/check_unenforced.py"
    "scripts/gate.py"
    "scripts/unenforced_scan.py"
    "scripts/unreachable_mounts.py"
    "scripts/unreachable_scan.py"
    "tools/nonos-kernel-link"
  ];
  kernelSource = src.crate "." kernelExtras;

  # The build script of the kernel asks git for the commit it names in its build
  # identity. There is no repository in the sandbox, so this answers with the
  # commit the flake was evaluated at.
  rev = self.shortRev or self.dirtyShortRev or "unknown";
  gitShim = pkgs.writeShellScriptBin "git" ''
    case "$*" in
      "rev-parse --short HEAD") echo ${rev} ;;
      *) echo "git $* is not available in the build sandbox" >&2; exit 1 ;;
    esac
  '';

  # The build time every artifact carries: the release date in
  # tools/nix/source-date-epoch, never the clock and those of never the commit. The
  # kernel signs it into its manifest, so the commit time made every commit,
  # a docs one included, a different kernel: the image a seal made on one
  # commit could not match a build of the commit that records it.
  epoch = lib.removeSuffix "\n" (builtins.readFile ./source-date-epoch);

  # The build script of the kernel signs a legacy manifest section with
  # NONOS_SIGNING_KEY and refuses a release build without one. Nothing reads
  # that section (the loader checks the signature the seal adds), so the build
  # passes the public build placeholder, 32 zero bytes, the value
  # nonos-ci/setup-signing-key.sh uses in scratch mode: not a secret, and the
  # same on every machine, so the kernel stays reproducible and no build
  # ever needs a key.
  placeholder = ''
    head -c 32 /dev/zero > $TMPDIR/build-placeholder.seed
    export NONOS_SIGNING_KEY=$TMPDIR/build-placeholder.seed
  '';

  # Every capsule the features of the kernel embed. A tool of the registry
  # (src/userspace/tool_capsules/apps.rs) is embedded under its own feature, which
  # nonos-tool-capsules turns on with every other, from target/upstream-*/bin.
  # A development-only tool has the same prebuilt path and is not one of
  # them: the kernel embeds it under its own feature alone
  # (src/userspace/tool_capsules/dev_tools.rs), which config.nix refuses
  # outside a development image, and no release seal writes its trust set.
  registryTool = e: !e.dev_only && builtins.match "target/upstream-[^/]+/bin/.*" e.prebuilt != null;
  shipped =
    enabled:
    builtins.filter (e: builtins.elem e.feature enabled
      || (registryTool e && builtins.elem "nonos-tool-capsules" enabled)) capsules.catalogue;
  # What the kernel embeds: the shipped set, with no dev_only capsule on a
  # release (ADR 0007). Every kernel path and kernelReady read it.
  embedded = cfg: let inherit (cfg) enabled; set = shipped enabled; dev = map (e: e.slug) (builtins.filter (e: e.dev_only) set); in
    assert lib.assertMsg (!cfg.release || dev == [ ])
      "profile ${cfg.profile} is a release, and a release kernel embeds no development-only capsule: ${toString dev}";
    set;

  # The capability ceiling of the image: every bit a capsule this profile ships
  # declares in its own ceiling, and no other. A profile that leaves out the
  # Linux personality cannot hand a capsule ForeignExec; one that ships About
  # holds AttestRead. The kernel bakes it (build.rs, src/security/image_ceiling).
  # An image that is not a release also holds each shipped capsule
  # CAPSULE_DEV_OPTIONAL_CAPS (capsules-dev.json), which its development seal
  # grants: without them in the ceiling, the spawn gate refuses the capsule
  # that requests one (the DrivePackages of vfs, tide DriveModels).
  devOptional = lib.listToAttrs (map (r: lib.nameValuePair r.slug r.dev_optional_caps)
    (builtins.filter (r: r.dev_optional_caps != "") (lib.importJSON ./capsules-dev.json)));
  ceilingOf =
    cfg: lib.foldl' (acc: e: lib.bitOr acc (lib.bitOr (lib.fromHexString e.caps_ceiling)
      (if cfg.release then 0 else lib.fromHexString (devOptional.${e.slug} or "0x0")))) 0 (embedded cfg);

  # A release takes the capsules as make declares them; an image that is not
  # a release takes the development set, which adds CAPSULE_DEV_CARGO_FEATURES.
  capsuleSet = cfg: if cfg.release then capsules.bySlug else capsules.bySlugDev;

  # The carried set of an image that is not a release (ADR 0007): what is not
  # dev_only, and each dev_only capsule a feature enables or a store group it
  # packs names, the groups chosen as tools/nonos_seal/store.py chooses them.
  storeJson = lib.importJSON ./store.json;
  groupsOf = cfg: let s = cfg.store; dev = !cfg.release; on = f: builtins.elem f cfg.enabled; in
    builtins.filter (g: s.${g} or true) [ "demo" "media" "linux" ] ++ lib.optional dev "dev"
    ++ lib.optional (s.cpython_tests or false) "cpython_tests" ++ lib.optional (dev && s.std_tests or false) "std_tests"
    ++ lib.optional (dev && s.wasm_spec or false) "wasm_spec" ++ lib.optional (dev && on "nonos-capsule-spawn-proof") "spawn_proof"
    ++ lib.concatMap (t: lib.optional (dev && on "nonos-capsule-${t}-test") "${t}_test") [ "java" "r" ] ++ lib.optional (on "nonos-capsule-wallpaper-catalog") "wallpapers" ++ lib.optional (dev && on "nonos-capsule-stage-reaper") "stage";
  storeNames = cfg: e: lib.any (f: builtins.elem f [ "${e.dir}/target/${e.target}/release/${e.bin}" e.cert e.manifest e.trailer ]
    || lib.hasPrefix "target/upstream-${e.slug}/" f) (lib.concatMap (g: map (x: x.file) storeJson.${g}) (groupsOf cfg));
  carried = cfg: e: !cfg.release && e.dev_only && (builtins.elem e.feature cfg.enabled || storeNames cfg e);
  devCarried = cfg: builtins.filter (e: !e.dev_only || carried cfg e) capsules.catalogue;
  devCapsules = cfg: assert lib.assertMsg (!cfg.release) "profile ${cfg.profile} is a release, which carries no development set";
    pkgs.linkFarm "nonos-capsules-dev" (map (e: { name = e.slug; path = (capsuleSet cfg).${e.slug}; }) (devCarried cfg));

  placeCapsules =
    cfg:
    lib.concatMapStrings (e: ''
      mkdir -p ${e.dir}/target/${e.target}/release
      cp ${(capsuleSet cfg).${e.slug}}/${e.bin} ${e.dir}/target/${e.target}/release/${e.bin}
      ${lib.optionalString (e.prebuilt != "") "mkdir -p $(dirname ${e.prebuilt}) && cp ${(capsuleSet cfg).${e.slug}}/${e.bin} ${e.prebuilt}"}
    '') (embedded cfg);

  # A configuration nonos.toml cannot have yet fails when it is built, saying
  # why, rather than when the flake is evaluated, so every other output and
  # check still evaluates.
  refuse =
    cfg: what:
    pkgs.runCommand "nonos-${what}-${cfg.name}-refused" { } ''
      echo ${lib.escapeShellArg cfg.blocked} >&2
      exit 1
    '';

  # The NONOS-TOOLS bundles a development image lays from its store groups
  # (ADR 0024): each entry whose path is /toolchains/<name>/<file> is read
  # only data too large to load, packed as the bundle <name> from the
  # capsule that carries it: the output devCapsules links and the seal packs
  # from, so the records are those of the bytes laid. An upstream output is
  # not rooted once its capsule has copied it, so the host may collect it
  # mid-build and build it again, and a build that is not bit for bit the
  # same would then give records the seal's pack can never match
  # (tools/nonos_dev_image_tests/test_region_sources.py). The kernel bakes
  # their records, taken through NONOS_TOOLCHAIN_RECORDS, which a release
  # kernel refuses (build_baked_trust_rule.rs), so a release lays none and
  # bakes the tree's records.bin alone. The records of the tree, which the
  # toolchains given with --toolchain have, are joined to them, so one image
  # lays both. The seal packs the same files and lays them only when their
  # records are the ones baked here (tools/nonos_seal/test_region.py).
  regionEntries = cfg: lib.optionals (!cfg.release)
    (builtins.filter (x: lib.hasPrefix "/toolchains/" x.path) (lib.concatMap (g: storeJson.${g}) (groupsOf cfg)));
  regionBundle = cfg: x:
    let
      parts = lib.splitString "/" x.path;
      m = builtins.match "target/upstream-([^/]+)/(.*)" x.file;
    in
    assert lib.assertMsg (builtins.length parts == 4) "a NONOS-TOOLS entry is /toolchains/<name>/<file>: ${x.path}";
    assert lib.assertMsg (m != null) "a NONOS-TOOLS entry comes from an upstream build: ${x.file}";
    { name = builtins.elemAt parts 2; file = builtins.elemAt parts 3;
      from = "${(capsuleSet cfg).${builtins.head m}}/${builtins.elemAt m 1}"; };
  regionSources = cfg: map (regionBundle cfg) (regionEntries cfg);
  regionRecords = cfg: pkgs.runCommand "nonos-region-records-${cfg.name}" { } ''
    tc=${hostTools.nonos-toolchain}/bin/nonos_toolchain
    mkdir -p $out bundles
    ${lib.concatMapStrings (b: ''
      mkdir -p tree/${b.name}
      cp ${b.from} tree/${b.name}/${b.file}
      $tc pack ${b.name} tree/${b.name} bundles/${b.name}.tc "$($tc budget ${b.name})"
    '') (regionSources cfg)}
    $tc records region.bin bundles/*.tc
    $tc join $out/records.bin region.bin ${src.root + "/nonos-data/toolchains/records.bin"}
  '';

  # A configuration with `capsuleBlobs = true` (default.nix *-blobs
  # outputs) links its capsule pieces.
  kernel = cfg:
    if cfg.blocked != null then refuse cfg "kernel"
    else if cfg.capsuleBlobs or false then kernelLink cfg { }
    else kernelFor cfg { };
  kernelBlobs = cfg: kernel (cfg // { capsuleBlobs = true; });
  kernelBlobsDropTest = cfg: kernelLink cfg { drop = "vfs.manifest"; };

  # The kernel embeds each shipped capsule certificate, manifest and STARK
  # trailer from nonos-data/trust, which the seal writes and a maintainer commits. A
  # capsule added since the last seal has none yet, so the kernel cannot be
  # built until the next seal; these are the capsules waiting for it.
  unsealed =
    cfg:
    map (e: e.slug) (builtins.filter (e: !(lib.all (f: builtins.pathExists (src.root + "/${f}")) [ e.cert e.manifest e.trailer ]))
      (embedded cfg));
  kernelReady = cfg: unsealed cfg == [ ];

  # The capsule pieces the seal rewrites. The kernel object never reads them,
  # so a capsule change or a reseal leaves it built.
  pieceSources = [ "nonos-data/trust/capsules" "nonos-data/trust/policy/zk_capsule_policy_root.bin" ];
  kernelObjectSource = src.crateWithout "." kernelExtras pieceSources;

  # `object` (feature nonos-capsule-blobs, off by default): the compile alone,
  # from a source without the pieces, its final link recorded by
  # tools/nonos-kernel-link in place of being run. kernelLink runs it.
  kernelFor =
    cfg:
    { object ? false }:
    rustBuild {
      name = "nonos-kernel-${lib.optionalString object "object-"}${cfg.name}";
      src = if object then kernelObjectSource else kernelSource;
      lockFiles = [ (src.root + "/Cargo.lock") ];
      buildStd = true;
      nativeBuildInputs = [ llvm.clang-unwrapped llvm.llvm gitShim ];
      script = ''
        # named_go.rs compiles in the pack of go-test, which no capsule piece
        # carries: staged for the object of a blobs kernel too.
        ${lib.optionalString (builtins.elem "nonos-capsule-go-test" cfg.enabled) "mkdir -p target/upstream-go-test && cp -r ${capsules.upstream.go-test}/pack target/upstream-go-test/pack"}
        ${lib.optionalString (!object) ''
          ${lib.optionalString (!kernelReady cfg) ''
            echo "the kernel embeds the trust set of every capsule it ships, and the tree has none for: ${toString (unsealed cfg)}; the seal writes it (tools/nix/README.md, Seal)" >&2
            exit 1
          ''}
          # A sealed manifest granting other caps than its Capsule.mk now says
          # would ship the old grant under the new code: the seal runs first.
          python3 scripts/check_sealed_caps.py ${lib.optionalString (!cfg.release) "--development "}${toString (map (e: e.slug) (embedded cfg))}
          ${placeCapsules cfg}
        ''}
        ${placeholder}
        python3 -c 'import struct; open("nonos-data/trust/policy/image_capability_ceiling.bin", "wb").write(struct.pack("<Q", ${toString (ceilingOf cfg)}))'
        # build.rs compiles the arch C with "clang" by name; on macOS the first
        # clang is the stdenv wrapper and adds host flags, so the kernel differed
        # between a macOS and a Linux host. Unwrapped first, as for the loader.
        export PATH=${llvm.clang-unwrapped}/bin:$PATH
        export SOURCE_DATE_EPOCH=${epoch} NONOS_USER_TARGET=x86_64-nonos-user
        ${lib.optionalString (!object && builtins.elem "nonos-boot-aggregate" cfg.enabled) "export NONOS_BOOT_AGGREGATE_DIR=${bootAggregate}"}
        ${lib.optionalString (regionEntries cfg != [ ]) "export NONOS_TOOLCHAIN_RECORDS=${regionRecords cfg}/records.bin"}
        ${lib.optionalString (cfg.lab.nic != "") ''
          export NONOS_LAB_NIC_BDF=${lib.escapeShellArg cfg.lab.nic} NONOS_LAB_ADDR=${lib.escapeShellArg cfg.lab.addr} NONOS_LAB_NETS=${lib.escapeShellArg cfg.lab.nets}
        ''}
        export LLVM_AR=${llvm.llvm}/bin/llvm-ar LLVM_RANLIB=${llvm.llvm}/bin/llvm-ranlib
        mkdir -p $out
        # The records this kernel bakes, for the seal to hold its region to.
        cp "''${NONOS_TOOLCHAIN_RECORDS:-nonos-data/toolchains/records.bin}" $out/toolchain-records.bin
        # The aggregate root this kernel is built with, for the seal to have it
        # signed (tools/nonos_seal/signed_root.py).
        ${lib.optionalString (!object && builtins.elem "nonos-boot-aggregate" cfg.enabled) "cp ${bootAggregate}/aggregate.root $out/aggregate.root"}
        ${lib.optionalString object ''
          printf '#!/bin/sh\nexec python3 %s record %s "$@"\n' "$PWD/tools/nonos-kernel-link" "$out/link" > $TMPDIR/record-link
          chmod +x $TMPDIR/record-link
          export CARGO_TARGET_X86_64_NONOS_LINKER=$TMPDIR/record-link
        ''}
        cargo build --frozen --release --target x86_64-nonos.json \
          -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem \
          --no-default-features --features ${lib.concatStringsSep "," (cfg.features ++ lib.optional object "nonos-capsule-blobs")}
        ${lib.optionalString (!object) "cp target/x86_64-nonos/release/nonos-kernel $out/nonos-kernel"}
        python3 scripts/check_unenforced.py --list > $out/unenforced.txt
      '';
    };

  # The nonos-capsule-blobs kernel: the recorded link of the object of kernelFor,
  # run with one object per capsule piece (tools/nonos-capsule-blobs), then
  # every piece read back out of the kernel byte for byte. Seconds, and the
  # only part a capsule change or a reseal reruns. With `drop` one piece is
  # left out, and the derivation succeeds only if the link fails naming it.
  kernelLink =
    cfg:
    { drop ? null }:
    let
      object = kernelFor cfg { object = true; };
      linkSource = src.paths ([ "tools/nonos-capsule-blobs" "tools/nonos-kernel-link" "tools/nix/capsules.json"
        "tools/nix/capsules-dev.json" "scripts/check_sealed_caps.py" ] ++ pieceSources);
      slugs = toString (map (e: e.slug) (embedded cfg));
      lld = "${pins.rust}/lib/rustlib/${pkgs.stdenv.hostPlatform.rust.rustcTarget}/bin/rust-lld";
      replay = "python3 tools/nonos-kernel-link replay ${object}/link ${lld} $TMPDIR/nonos-kernel $TMPDIR/capsule-blobs/*.o";
    in
    pkgs.runCommand "nonos-kernel-${cfg.name}-blobs${lib.optionalString (drop != null) "-drop-test"}" {
      nativeBuildInputs = [ pins.python llvm.llvm ];
    } ''
      cp -r ${linkSource} tree && chmod -R u+w tree && cd tree
      ${lib.optionalString (!kernelReady cfg) ''
        echo "the kernel links the trust set of every capsule it ships, and the tree has none for: ${toString (unsealed cfg)}; the seal writes it (tools/nix/README.md, Seal)" >&2
        exit 1
      ''}
      python3 scripts/check_sealed_caps.py ${lib.optionalString (!cfg.release) "--development "}${slugs}
      ${placeCapsules cfg}
      export OBJCOPY=${llvm.llvm}/bin/llvm-objcopy
      python3 tools/nonos-capsule-blobs make $TMPDIR/capsule-blobs ${slugs} ${lib.optionalString (drop != null) "--drop ${drop}"}
      mkdir -p $out
      ${if drop != null then ''
        if ${replay} 2> $TMPDIR/link.log; then
          echo "the kernel linked without ${drop}" >&2; exit 1
        fi
        grep -F "undefined symbol: __nonos_capsule_${builtins.replaceStrings [ "." ] [ "_" ] drop}_start" $TMPDIR/link.log
        cp $TMPDIR/link.log $out/link.log
      '' else ''
        ${replay}
        # As the postBuild of rustBuild does for every ELF it emits (rustbuild.nix).
        llvm-objcopy --remove-section .comment $TMPDIR/nonos-kernel $out/nonos-kernel
        python3 tools/nonos-capsule-blobs check $out/nonos-kernel $TMPDIR/capsule-blobs | tee $out/capsule-blobs.txt
        cp ${object}/unenforced.txt $out/unenforced.txt
        cp ${object}/toolchain-records.bin $out/toolchain-records.bin
      ''}
    '';

  # The public halves the bootloader compiles in. The kernel signing keys live
  # with the maintainers (nonos-bootloader/keys/, never committed); the seal copies their
  # .pub files here so a build of the loader needs no key, only the tree.
  kernelKeys = {
    ed25519 = "nonos-data/trust/keys/kernel_signing_ed25519.pub";
    mldsa65 = "nonos-data/trust/keys/kernel_mldsa65.pub";
    root = "nonos-data/trust/policy/kernel_attest_root.bin";
  };

  bootloader =
    cfg:
    rustBuild {
      name = "nonos-bootloader-${cfg.loader}";
      # The loader crates, and the kernel keys the seal commits for it.
      src = src.crate "nonos-bootloader" (builtins.filter (f: builtins.pathExists (src.root + "/${f}")) (builtins.attrValues kernelKeys));
      lockFiles = [ (src.root + "/nonos-bootloader/Cargo.lock") ];
      buildStd = false;
      rust = pins.rustUefi;
      nativeBuildInputs = [ llvm.clang-unwrapped llvm.llvm ];
      script = ''
        # build.rs asks for "clang" by name to cross-compile the ML-DSA C for
        # UEFI. On macOS the first clang is the stdenv wrapper, which adds host
        # flags (-fPIC) the UEFI target refuses; the unwrapped one goes first,
        # as it already is on Linux.
        export PATH=${llvm.clang-unwrapped}/bin:$PATH
        for f in ${kernelKeys.ed25519} ${kernelKeys.mldsa65} ${kernelKeys.root}; do
          [ -f "$f" ] || { echo "the bootloader compiles in $f, and the tree has none: the seal writes it (tools/nix/README.md, Seal)" >&2; exit 1; }
        done
        tail -c 32 ${kernelKeys.ed25519} > $TMPDIR/kernel_signing_ed25519.raw
        export SOURCE_DATE_EPOCH=${epoch}
        export NONOS_TRUST_ANCHOR_PUBKEY=$TMPDIR/kernel_signing_ed25519.raw
        export NONOS_MLDSA65_PUBKEY=$PWD/${kernelKeys.mldsa65}
        export NONOS_KERNEL_ATTEST_ROOT=$PWD/${kernelKeys.root}
        cd nonos-bootloader
        RUSTFLAGS='-C panic=abort -C target-feature=+crt-static --cfg curve25519_dalek_backend="serial" -Zlocation-detail=none -C link-arg=/DEBUG:NONE' \
          cargo build --frozen --release --target x86_64-unknown-uefi --features ${cfg.loader}
        mkdir -p $out
        cp target/x86_64-unknown-uefi/release/nonos_boot.efi $out/nonos_boot.efi
      '';
    };

  # The host programs the seal and the checks run (host-tools.nix).
  hostTools = import ./host-tools.nix { inherit rustBuild src; };
  # The boot aggregate of the development twin (nonos-boot-aggregate): every
  # capsule manifest of the trust set proved in one format 7 STARK, made again
  # only when a manifest or the prover changes (docs/security/boot-aggregate.md).
  bootAggregate = pkgs.runCommand "nonos-boot-aggregate" { } ''
    mkdir -p trust $out
    cp -r ${builtins.path {
      name = "nonos-capsule-manifests";
      path = src.root + "/nonos-data/trust/capsules";
      filter = p: _: lib.hasSuffix ".manifest.bin" p;
    }} trust/capsules
    ${hostTools.stark-enroll}/bin/nonos-stark-enroll aggregate trust $out
  '';
  # The loader compiles in the kernel public keys and root, which the seal
  # writes and a maintainer commits. Until the first seal is committed the tree has none,
  # and a build without them leaves the loader out and says so.
  loaderReady = lib.all (f: builtins.pathExists (src.root + "/${f}")) (builtins.attrValues kernelKeys);
in
{
  inherit kernel kernelBlobs kernelBlobsDropTest bootloader hostTools bootAggregate kernelKeys epoch rev loaderReady kernelReady unsealed shipped embedded capsuleSet placeCapsules
    carried devCarried devCapsules regionSources;
}
