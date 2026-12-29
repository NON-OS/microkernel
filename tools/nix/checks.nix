# `nix flake check`: every proof crate and every static check, each its own
# derivation, so a failure names itself and a pass is cached until its inputs
# change. The build is not green until all of these are.
#
# What stays in its own workflow, because it needs a network or a toolchain no
# lock can pin yet: Kani (cargo kani setup downloads CBMC), Verus, the
# Charon/Aeneas extraction, cargo-fuzz runs and the advisory feed of cargo-audit.
{ pkgs, lib, pins, cargo, rustBuild, src, capsules, config, image, self, starks, busybox, periodic, artifacts, sbom }:
let
  # The static and drift checks read the tree as a reviewer does, docs and
  # all; every cargo check reads only its own crate (tools/nix/inputs.py).
  root = src.everything;
  kernelSource = src.crate "." [ "x86_64-nonos.json" ];
  userlandDirs = builtins.attrNames (lib.filterAttrs (_: t: t == "directory") (builtins.readDir (src.root + "/userland")));
  kernelFeatureSets = [ "mldsa3,mlkem768" "mldsa2,mlkem512" "mldsa5,mlkem1024" "dbg-ring,heap-track" "crypto-curve25519" "crypto-ed25519-dalek" "nonos-dev-unconfined-dma,nonos-dev-unremapped-interrupts" "nonos-launch-trace,nonos-bringup-trace,nonos-syscall-token-mac-every-call,nonos-ro-page-tables" ];
  hasLock = d: builtins.pathExists (src.root + "/${d}/Cargo.lock");

  # Every *_proofs crate, and every crate whose manifest asks for the lane
  # ([package.metadata.nonos] test-lane = true), each mapped to its test-args.
  # scripts/check_test_lanes.py writes test-lanes.json from the manifests.
  lanes = lib.importJSON ./test-lanes.json;
  proofDirs =
    map (d: "userland/${d}") (builtins.filter (d: lib.hasSuffix "_proofs" d && hasLock "userland/${d}") userlandDirs)
    ++ builtins.attrNames lanes;

  # The live TPM suites run against a software TPM; a skipped live test fails
  # the check rather than passing quietly.
  needsTpm = [ "userland/tpm_enroll_proofs" "userland/tpm_key_proofs" ];
  # The proof crates that run x86 code or Linux system calls on the host, or
  # build ELF assembly: they pass on an x86_64 Linux machine, the only one that
  # has them, and are not part of the checks on any other. The screen goldens
  # of the store, the wallet, the lock, Files, the process manager, the
  # desktop menus, the City's proof panel and SimpleX are drawn on x86_64,
  # where their text rounds as recorded.
  needsX86Linux = [
    "userland/kernel_proofs" "userland/market_proofs" "userland/demo_screen_proofs"
    "userland/user_files_proofs" "userland/std_pal_proofs" "userland/loader_arm_proofs"
    "userland/capsule_wayland_proofs" "userland/store_screen_proofs"
    "userland/wallet_screen_proofs" "userland/lock_screen_proofs"
    "userland/files_screen_proofs" "userland/processes_screen_proofs"
    "userland/desktop_screen_proofs" "userland/city_screen_proofs"
    "userland/simplex_screen_proofs"
    # The Linux side of the latency comparison: raw x86_64 Linux system calls,
    # the thing it times (benchmarks/kernel-latency/src/raw.rs).
    "benchmarks/kernel-latency"
  ];
  # The proof crates whose lock reaches the OpenSSL of the host; their build script
  # needs pkg-config and the library. None now: deny.toml bans it in every
  # tracked lock (nonos-ci/lock_floor_check.py, NKA-2026-145).
  needsOpenssl = [ ];
  # The proof crates whose tests listen on the loopback. A macOS build sandbox
  # refuses bind() unless the derivation asks for local networking; Linux
  # has its own loopback and the derivation is left as it was there.
  needsLoopback = [ "userland/nsh_client_proofs" "userland/nsh_server_proofs" ];
  # The proof crates that run programs in the box of the forge: unshare and mount
  # build it, as the unprivileged build user, in namespaces of its own; pytest
  # and node run the suites a spec is judged by.
  needsBox = [ "userland/agent_forge_proofs" ];
  # rustBuild puts the plain pins.python first on PATH, and the box runs the
  # python3 it finds there. The sh of the build is bash; the box gets dash,
  # as Debian has it, so a bash-only .sh fails there as it does for a user.
  boxPython = pins.python.withPackages (p: [ p.pytest ]);
  boxSh = pkgs.runCommand "box-sh" { } "mkdir -p $out/bin; ln -s ${pkgs.dash}/bin/dash $out/bin/sh";
  # The crates whose binary refuses to compile without the release keys. Their
  # tests need none; clippy lints the binary too, so it gets stand-in public
  # keys (zero bytes in the envelopes build_trust reads), and nothing it builds
  # is kept.
  needsReleaseKeys = [ "tools/nonos-install-mac" ];
  # Lanes whose feature keeps the shipping binary from compiling until a
  # sign-off cfg is given by hand: only the test build is linted.
  lintTests = [ "tools/nonos-install-mac+partition" ];
  loopback = lib.optionalAttrs pkgs.stdenv.isDarwin { __darwinAllowLocalNetworking = true; };
  # certtool is what swtpm_localca signs the EK certificate with.
  tpmTools = [ pins.swtpm pkgs.tpm2-tools pkgs.openssl pkgs.gnutls ];

  # The proof crates handed the periodic cache nonos.shield ships, by
  # NONOS_PERIODIC_CACHE, as capsules.nix hands it to the capsule. A test that
  # finds it missing says so, and the check fails on that line.
  needsPeriodic = [ "userland/shield_vectors_proofs" ];

  # A shell repository of the tree, so the checks that ask git which files are
  # tracked get a real answer instead of an empty list.
  gitTree = ''
    # git takes a macro attribute ([attr] ...) only in a top-level
    # .gitattributes, and from 2.55 on fails on one below it, as the vendored
    # pqclean tree has (third_party/pqclean/.gitattributes): the line is taken
    # out in this throwaway copy, and the committed file is untouched. The
    # pqclean pin check reads the HEAD of this copy and undoes the same edit
    # before it hashes .gitattributes (nonos-ci/check-pqclean-pin.sh). The add
    # is forced, so the copy holds the committed files a .gitignore names too,
    # as .cargo is; no file git does not hold is in the source of a check, so
    # nothing else comes with them.
    find third_party -name .gitattributes -type f \
      -exec sed -i 's/^\[attr\]/# [attr]/' {} + 2>/dev/null || true
    git init -q . && git add -A -f && git -c user.name=nix -c user.email=nix@localhost commit -q -m tree
  '';

  # Every proof crate passes clippy with -D warnings over all its targets,
  # except these, which are not clean yet. The lists only shrink: a crate
  # leaves when it is fixed, and a new crate joins none of them.
  #   lintLib   clean in the library, not yet in its tests (verify.yml linted
  #             only the library)
  #   lintNone  never linted before the flake, and not clean
  lintLib = [
    "capsule_browser_proofs" "crypto_proofs" "fs_proofs" "http_proofs"
    "nym_reply_proofs" "route_proof_proofs"
  ];
  lintNone = [ "editor_proofs" "input_proofs" ];
  clippy =
    dir: features:
    let
      name = builtins.baseNameOf dir;
    in
    if builtins.elem name lintNone then ""
    else if builtins.elem name lintLib then "cargo clippy --frozen --release ${features} -- -D warnings"
    else "cargo clippy --frozen --release --all-targets ${features} -- -D warnings";

  # What the manifest of a marked crate adds to cargo test, as the does of nonos-sign.
  testArgs = key: lanes.${key} or "";

  # A feature lane is <dir>+<feature> (feature-lanes in the manifest): the
  # crate tests and its lint again with that feature on.
  laneParts = key: lib.splitString "+" key;
  laneName = key: "proofs-${builtins.replaceStrings [ "+" ] [ "-" ] (builtins.baseNameOf key)}";

  proof =
    key:
    let
      dir = builtins.head (laneParts key);
      features = lib.concatMapStrings (f: "--features ${f}") (builtins.tail (laneParts key));
      tpm = builtins.elem dir needsTpm;
      cache = builtins.elem dir needsPeriodic;
      ssl = builtins.elem dir needsOpenssl;
      box = builtins.elem dir needsBox;
      keys = builtins.elem dir needsReleaseKeys;
    in
    rustBuild {
      name = laneName key;
      # Its crate, the crates it reaches and the sources it mounts by #[path].
      src = src.crate dir [ ];
      lockFiles = [ (src.root + "/${dir}/Cargo.lock") ];
      nativeBuildInputs = [ pkgs.git ] ++ lib.optionals tpm tpmTools ++ lib.optionals ssl [ pkgs.pkg-config ]
        ++ lib.optionals box [ pkgs.util-linux pkgs.nodejs ];
      extra = lib.optionalAttrs ssl { buildInputs = [ pkgs.openssl ]; }
        // lib.optionalAttrs (builtins.elem dir needsLoopback) loopback;
      # Overflow checks stay on in the release test build. Capsules ship
      # without them, so an overflow wraps silently on a device; a proof built
      # the same way agrees with the wrapped value and passes. net.ntp 1968
      # timestamp wrapped the clock that way, with its proof green.
      script = ''
        export RUST_TEST_THREADS=1
        ${lib.optionalString box "export PATH=${boxPython}/bin:${boxSh}/bin:$PATH"}
        ${lib.optionalString cache "export NONOS_PERIODIC_CACHE=${periodic}/periodic.top"}
        cd ${dir}
        cargo test --frozen --release --config profile.release.overflow-checks=true ${testArgs key} 2>&1 | tee $TMPDIR/test.log
        ${lib.optionalString tpm ''
          if grep -E "live test skipped|certificate test skipped|live derivation not exercised" $TMPDIR/test.log; then
            echo "a live TPM test was skipped" >&2; exit 1
          fi
        ''}
        ${lib.optionalString cache ''
          if grep "real cache test skipped" $TMPDIR/test.log; then
            echo "a real periodic cache test was skipped" >&2; exit 1
          fi
        ''}
        ${lib.optionalString keys ''
          head -c 32 /dev/zero > $TMPDIR/stand-in.ed25519
          { printf 'NONOSPK1\003\007\240'; head -c 1952 /dev/zero; } > $TMPDIR/stand-in.mldsa
          export NONOS_TRUST_ANCHOR_PUBKEY=$TMPDIR/stand-in.ed25519 NONOS_MLDSA65_PUBKEY=$TMPDIR/stand-in.mldsa
        ''}
        ${if builtins.elem key lintTests then "cargo clippy --frozen --release --tests ${features} -- -D warnings" else clippy dir features}
        mkdir -p $out && cp $TMPDIR/test.log $out/
      '';
    };

  # The live TPM suites need tpm2-tools, which nixpkgs builds only for Linux,
  # so they run on every Linux machine and in CI, and not on a Mac.
  proofChecks = lib.listToAttrs (map (d: lib.nameValuePair (laneName d) (proof d))
    (builtins.filter (d:
      (pkgs.stdenv.hostPlatform.isLinux || !(builtins.elem d needsTpm))
      && (pkgs.stdenv.hostPlatform.isx86_64 && pkgs.stdenv.hostPlatform.isLinux
          || !(builtins.elem (builtins.head (laneParts d)) needsX86Linux))) proofDirs));

  # A cargo build or test of one crate against its lock, as a check.
  cargoCheck =
    { name, dir, script, buildStd ? false, extra ? [ ], source ? src.crate dir [ ] }:
    rustBuild {
      inherit name buildStd;
      src = source;
      lockFiles = [ (src.root + "/${dir}/Cargo.lock") ];
      nativeBuildInputs = [ pkgs.git ] ++ extra;
      script = ''
        ${script}
        mkdir -p $out
      '';
    };

  # The rest of what verify.yml ran with cargo.
  cargoChecks = {
    # The lint of the verification engine, and its scan of shipping code for
    # panics and stubs.
    nonos-verify = cargoCheck {
      name = "nonos-verify";
      dir = "nonos-verify";
      # hygiene scans the shipping code of the whole tree.
      source = root;
      script = ''
        cargo clippy --frozen --manifest-path nonos-verify/Cargo.toml --all-targets -- -D warnings
        cargo run --frozen --manifest-path nonos-verify/Cargo.toml -- hygiene
      '';
    };
    # The kernel self-attestation proof of concept: embed, footer parse, boot
    # verify and the attacks on each.
    attest-poc = cargoCheck {
      name = "attest-poc";
      dir = "nonos-bootloader/tools/embed-trailer";
      script = "cargo test --frozen --release --manifest-path nonos-bootloader/tools/embed-trailer/Cargo.toml --test kernel_self_attest_poc";
    };
    # The attestation red-team battery, its JSON verdict, and the parser fuzz.
    attest-battery = cargoCheck {
      name = "attest-battery";
      dir = "security/nonos-secops";
      source = src.crate "security/nonos-secops" [ "security/tests" ];
      script = "bash security/tests/run.sh 50000";
    };
    # The DOM prelude of the browser, run under node against its own tests.
    qjs-prelude = pkgs.runCommand "qjs-prelude" { src = src.paths [ "userland/nonos_qjs" "userland/capsule_browser/src/browser/http/request.rs" ]; nativeBuildInputs = [ pkgs.nodejs ]; } ''
      cd $src/userland/nonos_qjs && node tests/prelude/run.mjs
      touch $out
    '';
  }
  # Features no profile enables still type-check, one kernel cargo check per
  # set on top of microkernel-core, so the code behind them cannot rot unseen.
  # scripts/check_dark_features.py reads kernelFeatureSets as this lane.
  // lib.listToAttrs (map (set: lib.nameValuePair "kernel-features-${builtins.replaceStrings [ "," ] [ "-" ] set}" (cargoCheck {
    name = "kernel-features-${builtins.replaceStrings [ "," ] [ "-" ] set}";
    dir = ".";
    source = kernelSource;
    buildStd = true;
    extra = [ pins.llvm.clang-unwrapped pins.llvm.llvm ];
    script = ''
      head -c 32 /dev/zero > $TMPDIR/build-placeholder.seed
      export NONOS_SIGNING_KEY=$TMPDIR/build-placeholder.seed
      cargo check --frozen --target x86_64-nonos.json -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem \
        --no-default-features --features microkernel-core,${set}
    '';
  })) kernelFeatureSets);

  # Every profile kernel type-checks with exactly the features nonos.toml
  # resolves for it, so a profile that names a feature its code cannot build
  # with fails here and not on the machine of a maintainer. The capsule ELFs the kernel
  # embeds are one-byte stand-ins, and so is the trust set of a capsule the seal
  # has not written yet: this checks the code, `nix build` checks the image.
  # One byte, not none: a capsule built in with an empty file fails to compile
  # (each embed `const _: () = assert!`), as the should of a real build.
  # The files each stand-in is made at, one a line. A file, not the script:
  # written inline, one command per file, the script outgrew the 128 KiB a
  # single environment string may hold, and every profile check failed to
  # start ("Argument list too long").
  standIns = pkgs.writeText "kernel-profile-stand-ins" (lib.concatMapStrings (f: f + "\n")
    (lib.concatMap (e: [ "${e.dir}/target/${e.target}/release/${e.bin}" e.cert e.manifest e.trailer ]
      ++ lib.optional (e.prebuilt != "") e.prebuilt) capsules.catalogue));

  profileChecks = lib.mapAttrs' (p: _:
    let
      cfg = config.resolve (config.file // { profile = p; });
    in
    lib.nameValuePair "kernel-profile-${p}" (cargoCheck {
      name = "kernel-profile-${p}";
      dir = ".";
      source = kernelSource;
      buildStd = true;
      extra = [ pins.llvm.clang-unwrapped pins.llvm.llvm ];
      script = ''
        head -c 32 /dev/zero > $TMPDIR/build-placeholder.seed
        export NONOS_SIGNING_KEY=$TMPDIR/build-placeholder.seed
        ${lib.optionalString (cfg.lab.nic != "") ''
          export NONOS_LAB_NIC_BDF=${lib.escapeShellArg cfg.lab.nic} NONOS_LAB_ADDR=${lib.escapeShellArg cfg.lab.addr} NONOS_LAB_NETS=${lib.escapeShellArg cfg.lab.nets}
        ''}
        while IFS= read -r f; do
          [ -e "$f" ] || { mkdir -p "$(dirname "$f")"; printf '\0' > "$f"; }
        done < ${standIns}
        cargo check --frozen --target x86_64-nonos.json -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem \
          --no-default-features --features ${lib.concatStringsSep "," cfg.features}
      '';
    })) config.profiles;

  python = pins.pythonTools;

  static =
    name: script:
    pkgs.runCommand "static-${name}" ({
      src = root;
      nativeBuildInputs = [ python pkgs.git pkgs.jq pkgs.gnugrep pkgs.gawk pkgs.findutils pkgs.diffutils pkgs.bash pkgs.which pkgs.b3sum pkgs.gnupg pins.rust pkgs.binutils pkgs.gnumake ];
    } // loopback) ''
      cp -r $src tree && chmod -R u+w tree && cd tree
      ${gitTree}
      ${script}
      touch $out
    '';

  scripts = s: lib.concatMapStrings (c: "python3 ${c}\n") s;

  staticChecks = {
    # verify.yml, hygiene. test_floor_approve makes its P-256 keys with openssl and
    # nonos_receipt_tests its throwaway signing keys with ssh-keygen, and nonos_image_twice
    # its FAT volumes with mtools, which the shared static inputs lack.
    static-hygiene = static "hygiene" ("export PATH=${lib.getBin pkgs.openssl}/bin:${lib.getBin pkgs.openssh}/bin:${lib.getBin pkgs.mtools}/bin:$PATH\n" + scripts [
      "scripts/check_stubs.py --self-test" "scripts/check_stubs.py"
      "scripts/check_allows.py --self-test" "scripts/check_allows.py"
      "scripts/check_unreachable.py --self-test" "scripts/check_unreachable.py"
      "scripts/cap_audit_kill.py --self-test" "scripts/cap_audit_kill.py --strict"
      "scripts/check_attest_probe_caps.py --self-test" "scripts/check_attest_probe_caps.py"
      "-m unittest discover -s tools/nonos_preflight -t tools -p 'test_*.py'" "tools/nonos-preflight --skip-inputs" "-m tools.nonos_seal.stale --self-test"
      "scripts/check_driver_proofs.py"
      "scripts/check_dark_features.py --self-test" "scripts/check_dark_features.py"
      "scripts/check_test_lanes.py --self-test" "scripts/check_test_lanes.py"
      "-m unittest discover -s tools/nonos_selftest -p 'test_*.py'"
      "-m unittest discover -s tools/extraction -p 'test_*.py'"
      "-m unittest discover -s tools/agentproof_gauntlet -t tools -p 'test_*.py'"
      # The market catalogue tool suite but its mutants (market-catalogue-mutants);
      # its digests are BLAKE3, so b3sum.
      "-m unittest discover -s tools/nonos_market_catalogue -t tools -p 'test_[!m]*.py'"
      # The other tools' suites, each a few seconds; check_tool_suites fails
      # on any tools/ test file no lane here or in run-static-checks.sh runs.
      "-m unittest discover -s tools/nonos_city_gate -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_make_help -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_make_words -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_inspect -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_scope -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_config -t tools -p 'test_*.py'" "-m unittest discover -s tools/nonos_menu -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_doctor -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_data_plan -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_linux_pack -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_linux_sources -t tools -p 'test_*.py'"
      # The fetch check's own suite; the check itself asks the network and runs
      # only by hand and weekly (fetch-reach.yml).
      "-m unittest discover -s tools/nonos_fetch_reach -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_mirror_folder -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/zk_root_cache -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_office_roundtrip -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/doc_inventory -p 'test_*.py'"
      "-m unittest discover -s tools/doc_style -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_qemu -t tools -p 'test_*.py'"
      # The SimpleX rig's SMP server: its pin, its setup and the pair check's frames.
      "-m unittest discover -s tools/nonos_smp_rig -t tools -p 'test_*.py'"
      # The Go patch series applies in order on the files it creates.
      "-m unittest discover -s tools/nonos_go_patches -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_nsh_lane -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_records -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_cut_boot -t tools -p 'test_*.py'" "-m unittest discover -s tools/nonos_apple_bench -t tools -p 'test_*.py'"
      # The whole walk of the test image, judged row by row and boot by boot.
      "-m unittest discover -s tools/nonos_full_walk -t tools -p 'test_*.py'"
      # The full run of the full image as one command: its stages, limits and dry run.
      "-m unittest discover -s tools/nonos_full_run -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_privacy -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/doc_audit -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_proofs_affected -t tools -p 'test_*.py'" "-m unittest discover -s tools/nonos_capsule_check -t . -p 'test_*.py'"
      "-m unittest discover -s tools/bench_receive -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/hwmatrix -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/acpi_corpus -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_qwen_tier -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_rust_musl -t tools -p 'test_*.py'"
      # A pinned source from the mirror, upstream or the cache, and no build script fetching on its own.
      "-m unittest discover -s tools/nonos_source_fetch -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_zig -t tools -p 'test_*.py'" "-m unittest discover -s tools/nonos_node -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_lua -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_perl -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_php -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_ocaml -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_kotlin -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_erlang -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_go_std -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_haskell -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_elixir -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_r -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_swift -t tools -p 'test_*.py'" "-m unittest discover -s tools/nonos_dart -t tools -p 'test_*.py'" "-m unittest discover -s tools/nonos_dotnet -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_builtins -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_llvm -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_rustc -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_ruby -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_java -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_rust_sysroot -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_libc_compare -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_build_budget -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_libcxx_tests -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_go_compare -t tools -p 'test_*.py'"
      # The call probe for Go programs built for NONOS, and its trap check.
      "-m unittest discover -s tools/nonos_go_probe -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_test262 -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_wasm_spec -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_zero_state -t tools -p 'test_*.py'"
      # The boot walk of ci-boot-smoke: setup by keys, a screen deaf to keys refused.
      "-m unittest discover -s tools/nonos_boot_walk -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_bringup_gate -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_release_tests -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_image_twice -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_repro_twice -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_crate_twice -t tools -p 'test_*.py'"
      # The full walk of the one image: every row and boot judged, per area.
      "-m unittest discover -s tools/nonos_full_walk -t tools -p 'test_*.py'"
      # The full run of the full image as one command: its stages, limits and dry run.
      "-m unittest discover -s tools/nonos_full_run -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_sbom -t tools -p 'test_*.py'"
      # The shard plan of the flake checks in CI, and its weight files.
      "-m unittest discover -s tools/nonos_ci_shards -t tools -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_tide_ladder -t tools -p 'test_*.py'"
      # Flat modules (test_serves imports test_features), so no -t.
      "-m unittest discover -s tools/nonos_dev_image_tests -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_receipt_tests -p 'test_*.py'"
      "-m unittest discover -s tools/wallet_e2e -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_capsule_blobs_tests -p 'test_*.py'"
      "-m unittest discover -s tools/nonos_check_report_tests -p 'test_*.py'"
      "scripts/check_tool_suites.py --self-test" "scripts/check_tool_suites.py"
      # What make runs outside the flake shell, held to make 3.81, bash 3.2 and Python 3.9.
      "scripts/check_host_portable.py --self-test" "scripts/check_host_portable.py"
    ]);
    # The film pipeline (tools/nonos-media): its suites cut, encode and check
    # real video, so they need ffmpeg with x264, libaom, librsvg and libass,
    # Python with numpy and Pillow, and zbar and qrencode for the companion
    # screen; the shared static inputs carry none of them, so a lane of its own.
    media-pipeline = pkgs.runCommand "static-media" ({
      src = root;
      nativeBuildInputs = [ (pkgs.python3.withPackages (p: [ p.numpy p.pillow ])) pkgs.ffmpeg-full
        pkgs.zbar pkgs.qrencode pkgs.git pkgs.bash pkgs.fontconfig ];
    } // loopback) ''
      cp -r $src tree && chmod -R u+w tree && cd tree
      ${gitTree}
      export HOME=$TMPDIR FONTCONFIG_FILE=${pkgs.fontconfig.out}/etc/fonts/fonts.conf
      python3 -m unittest discover -s tools/nonos-media -t tools/nonos-media -p 'test_*.py'
      touch $out
    '';
    # Every licence in the bill of materials is one deny.toml allows; cargo deny
    # reads the root lock alone (tools/nonos_sbom/allowed.py).
    sbom-licences = pkgs.runCommand "sbom-licences" { nativeBuildInputs = [ pins.python ]; } ''
      mkdir -p py && cp -r ${builtins.path { path = self + "/tools/nonos_sbom"; name = "nonos_sbom"; }} py/nonos_sbom
      PYTHONPATH=py python3 -m nonos_sbom.allowed ${sbom} ${builtins.path { path = self + "/deny.toml"; name = "deny.toml"; }} py/nonos_sbom/beside.json ${./store.json} ${./firmware.json}
      touch $out
    '';
    # Each tree under userland/upstream-src against the .crate its record pins:
    # every file not recorded as a NONOS change is the crate's own.
    upstream-src = let
      trees = lib.filterAttrs (_: r: r ? crate) (lib.importJSON ./upstream-src.json).trees;
      crates = pkgs.linkFarm "upstream-src-crates" (lib.mapAttrsToList (_: r: {
        name = "${r.crate}-${r.version}.crate";
        path = pkgs.fetchurl {
          name = "crate-${r.crate}-${r.version}.tar.gz";
          url = "https://static.crates.io/crates/${r.crate}/${r.crate}-${r.version}.crate";
          sha256 = r.sha256;
        };
      }) trees);
    in static "upstream-src" "python3 scripts/check_upstream_src.py --self-test\npython3 scripts/check_upstream_src.py --crates ${crates}\n";
    # The mutants of the catalogue: the suite once a mutant, so a lane of its own.
    market-catalogue-mutants = static "catalogue-mutants" (scripts [
      "-m unittest discover -s tools/nonos_market_catalogue -t tools -p 'test_mutants.py'"
    ]);
    # verify.yml, abi-contracts and syscall-reach
    static-abi = static "abi" (scripts [
      "scripts/check_syscall_abi.py --self-test" "scripts/check_syscall_abi.py" "scripts/check_abi_stable.py"
      "nonos-ci/attack_suite_check.py --self-test" "nonos-ci/boot_attest_check.py --self-test"
      "nonos-ci/release_seal_refusal.py --self-test"
      "scripts/check_fetch_retry.py --self-test" "scripts/check_fetch_retry.py"
      "scripts/check_capsule_ports.py --self-test" "scripts/check_capsule_ports.py"
      "scripts/check_handoff_mirror.py --self-test" "scripts/check_handoff_mirror.py"
      "scripts/check_blk_wire.py --self-test" "scripts/check_blk_wire.py"
      "scripts/check_prebuilt.py" "scripts/check_syscall_args.py" "scripts/gen_caps_abi.py --self-test" "scripts/check_caps_abi.py"
      "scripts/check_userland_caps.py" "scripts/check_cap_parity.py" "scripts/check_service_caps.py"
      "scripts/check_baked_names.py --self-test" "scripts/check_baked_names.py"
      "scripts/check_copy_only_features.py --self-test" "scripts/check_copy_only_features.py"
      "tools/nonos-cap-audit --self-test" "tools/nonos-cap-audit"
      "tools/nonos-pcap-egress --self-test" "tools/nonos_egress/mutants.py" "tools/nonos-efi-vars --self-test" "scripts/check_sealed_caps.py --self-test"
      "scripts/check_thread_redirect_cap.py --self-test" "scripts/check_thread_redirect_cap.py"
      "scripts/check_tool_start_caps.py --self-test" "scripts/check_tool_start_caps.py"
      "scripts/cap_audit_local_sign.py --self-test" "scripts/cap_audit_local_sign.py"
      "scripts/check_kernel_wait.py --self-test" "scripts/check_kernel_wait.py"
      "scripts/check_redacted_addresses.py --self-test" "scripts/check_redacted_addresses.py"
      "scripts/check_volume_io.py --self-test" "scripts/check_volume_io.py"
      "scripts/check_pending_order.py --self-test" "scripts/check_pending_order.py"
      "scripts/check_attest_params.py" "tools/nonos-assumptions --self-test" "tools/nonos-assumptions"
      "scripts/check_unenforced.py" "scripts/check_unenforced.py --self-test"
      "tools/ratchets/linux_calls.py --self-test"
      "tools/nonos-linux-coverage --baseline scripts/baselines/linux-syscalls.txt --needed userland/capsule_linux/abi/toolchain-calls.txt"
      "tools/nonos-wayland-coverage --baseline scripts/baselines/wayland-globals.txt"
      "tools/ratchets/disclosure.py" "tools/nonos-mutant --check"
      "tools/ratchets/proof_holes.py"
      "tools/nonos-ui-measure --self-test" "tools/nonos-unit-check --self-test"
      "scripts/check_syscall_reach.py --baseline scripts/baselines/syscall-unreachable-count.txt"
      "nonos-ci/check-ui-copy.py --self-test" "nonos-ci/check-ui-copy.py"
    ]);
    # Every capsule a release profile ships has its sealed trust set, but for
    # those scripts/baselines/unsealed.txt names, which may only shrink.
    static-release-trust =
      let
        resolved = map (p: config.resolve (config.file // { profile = p; })) (builtins.attrNames config.profiles);
        slugs = lib.unique (lib.concatMap (c: map (e: e.slug) (image.shipped c.enabled)) (builtins.filter (c: c.release) resolved));
      in
      static "release-trust" (scripts [
        "scripts/check_release_trust.py --self-test"
        "scripts/check_release_trust.py --baseline scripts/baselines/unsealed.txt --doc docs/build/feature-inventory-carried.md ${toString slugs}"
      ]);
    # make nonos-mk-static: the grep gates over the whole tree, and the docs
    # links, which reach files the proofs-docs_pack source leaves out.
    # check-fetch drives the musl fetch script, which takes its tarball with
    # curl, over file:// URLs alone; the development keys are made by openssl.
    # NONOS_STATIC_IN_FLAKE skips the blocks static-hygiene and
    # market-catalogue-mutants run on the same system (check_tool_suites).
    static-tree = static "tree" ''
      export HOME=$TMPDIR CARGO_NET_OFFLINE=true PATH=${lib.getBin pkgs.curl}/bin:${lib.getBin pkgs.openssl}/bin:$PATH
      NONOS_STATIC_IN_FLAKE=1 bash nonos-ci/run-static-checks.sh
      cargo test --release --frozen --manifest-path tools/docs_pack/Cargo.toml --test links
    '';
    # verify.yml, evidence-manifest
    static-evidence = static "evidence" ''
      bash verification/evidence/collect-evidence.sh > $TMPDIR/EVIDENCE.json
      diff -u verification/evidence/EVIDENCE.json $TMPDIR/EVIDENCE.json
      jq -e '.proof_systems.lean_specification.sorry_count == 0' $TMPDIR/EVIDENCE.json
      python3 tools/ratchets/proven_functions.py --root .
    '';
  };

  # The inputs of the flake, held to the tree they mirror.
  driftChecks = {
    # capsules.json and store.json are what make prints about the capsules
    # and the store; a Capsule.mk or store entry edited without regenerating
    # them fails here.
    catalogues = pkgs.runCommand "catalogues" {
      src = root;
      nativeBuildInputs = [ pkgs.gnumake python pkgs.findutils pkgs.coreutils pins.rust ];
    } ''
      cp -r $src tree && chmod -R u+w tree && cd tree
      for c in capsule capsule-dev store; do
        make -s --no-print-directory NONOS_IN_FLAKE=1 NONOS_QUIET=1 nonos-mk-$c-catalogue 2>/dev/null > $TMPDIR/$c.json
      done
      python3 tools/nix/catalogues.py --check
      touch $out
    '';
    # profiles.json is each profile as config.nix resolves it, which
    # tools/nonos-preflight reads with no nix; a profile, a feature or
    # nonos.toml changed without `tools/nonos-preflight --write-profiles`
    # fails here.
    profiles-json = pkgs.runCommand "profiles-json" { nativeBuildInputs = [ pkgs.jq pkgs.diffutils ]; } ''
      jq -S . ${pkgs.writeText "profiles.json" (builtins.toJSON (import ./profiles.nix { inherit lib; root = src.root; }))} > want
      jq -S . ${src.root + "/tools/nix/profiles.json"} > have
      diff -u have want || { echo "tools/nix/profiles.json is stale: run tools/nonos-preflight --write-profiles"; exit 1; }
      touch $out
    '';
    # Every capsule make builds is built for the user target asked of it
    # (nonos-ci/check-capsule-targets.py): until C-23 the rule built x86_64
    # whatever the aarch64 lanes asked. make -n only, so nothing is built.
    capsule-targets = pkgs.runCommand "capsule-targets" {
      src = root;
      nativeBuildInputs = [ pkgs.gnumake python pkgs.findutils pkgs.coreutils pins.rust ];
    } ''
      cp -r $src tree && chmod -R u+w tree && cd tree
      export HOME=$TMPDIR
      python3 nonos-ci/check-capsule-targets.py
      touch $out
    '';
    # The shell character-width table is what the pinned Unicode database
    # gives (tools/nonos-unicode-width/gen.py): a table edited by hand, or a
    # generator changed without writing the table again, fails here. -I keeps
    # the tree files off the import path of the interpreter.
    unicode-width = pkgs.runCommand "unicode-width" {
      src = root;
      nativeBuildInputs = [ pins.pythonUnicode ];
    } ''
      cp -r $src tree && chmod -R u+w tree && cd tree
      python3 -I tools/nonos-unicode-width/gen.py --check
      touch $out
    '';
    # inputs.json is what each cargo build reads; a path dependency, #[path]
    # or include added without regenerating it fails here.
    # Forced: the tree tracks a few files .gitignore names, as the flake
    # source holds them, and the table is computed over exactly that source.
    inputs = static "inputs" "git add -A -f . && python3 tools/nix/inputs.py --check";
    # Every git commit a Cargo.lock names has an entry in git-sources.json.
    git-pins = static "git-pins" "python3 tools/nonos-nix-pin --check";
    # The pins of the wallpaper catalog are the files the collection packs.
    wallpaper-pins = static "wallpaper-pins" "python3 tools/nonos-wallpaper-pack check";
    # Every manifest follows STARKs main and every lock names the commit
    # flake.lock pins, so STARKs has one pin and it is that of the flake.
    starks-pin = static "starks-pin" "python3 tools/nonos-starks-sync --check --rev ${starks.rev}";
    # The wallet vectors Test 5 proves on the machine (userland/
    # capsule_shield_vectors) are STARKs' own, at the commit flake.lock pins.
    shield-vectors-pin = pkgs.runCommand "shield-vectors-pin" { } ''
      for v in transfer-eth withdraw-eth transfer-nox withdraw-nox; do
        for f in request.json seed.json entropy.hex proof.json proof-format7.bin; do
          cmp ${starks}/spec/wallet-vectors-not-before/$v/$f ${src.root + "/userland/capsule_shield_vectors/vectors"}/$v/$f
        done
      done
      touch $out
    '';
    # nonos-shield-prove, the prover nonos.shield proves with, reproduces
    # those four vectors byte for byte and verifies them, at the STARKs
    # commit flake.lock pins. Four proofs of minutes each, so its own check,
    # not the proof lane.
    shield-prove-vectors = cargoCheck {
      name = "shield-prove-vectors";
      dir = "nonos-shield-prove";
      script = ''
        export STARKS_SPEC=${starks}/spec
        cd nonos-shield-prove
        cargo test --frozen --release --features parallel -- --include-ignored
      '';
    };
    # Test 5 on the host: shield_vectors_proofs' binary proves the four wallet
    # vectors with capsule_shield_vectors' own modules, transfer-eth from
    # nothing (the tree it builds held to the shipped cache) and the other
    # three from the shipped cache, each held to the pinned bytes. About four
    # minutes, so its own check: the cargo test of the proof lane never runs the
    # binary.
    shield-vectors-prove = cargoCheck {
      name = "shield-vectors-prove";
      dir = "userland/shield_vectors_proofs";
      script = ''
        export NONOS_PERIODIC_CACHE=${periodic}/periodic.top
        cd userland/shield_vectors_proofs
        cargo run --frozen --release
      '';
    };
    # The committed BusyBox, which make embeds, is the one the flake builds
    # from source. Linux only, as CI checks it; a Mac builds its own anyway.
    busybox-source = pkgs.runCommand "busybox-source" { } (if pkgs.stdenv.hostPlatform.isLinux then ''
      cmp ${busybox}/busybox ${src.root + "/userland/capsule_linux/guests/busybox.elf"}
      touch $out
    '' else "touch $out");
    # The standard library lock -Zbuild-std resolves against, held to the
    # pinned those of toolchain.
    rust-src-lock = pkgs.runCommand "rust-src-lock" { } ''
      cmp ${cargo.rustSrcLock} $(readlink -f ${pins.rust}/lib/rustlib/src)/rust/library/Cargo.lock
      touch $out
    '';
    # nonos.toml resolves, for every profile, against the features of Cargo.toml;
    # a release image that asks for the meter fails to evaluate, while its
    # development twin, the same request with dev = true, resolves; and every
    # development twin carries the meter, and settle unless the profile takes
    # the network out. Neither nsh capsule resolves for a release profile that does
    # not start from nonos-server, or for a standard loader on qemu; the qemu
    # development twin takes both.
    config =
      let
        names = builtins.attrNames config.profiles;
        meter = p: dev: { profile = p; inherit dev; features = [ "nonos-capsule-payment" ]; };
        nshFeatures = [ "nonos-capsule-nsh-attest" "nonos-capsule-nsh-front" ];
        nsh = p: f: dev: { profile = p; inherit dev; features = [ f ]; };
        goFeatures = [ "nonos-capsule-go-proof" "nonos-capsule-go-tests" ];
        resolves = raw: (builtins.tryEval (builtins.deepSeq (config.resolve raw).features true)).success;
        release = builtins.filter (p: config.profiles.${p}.loader != "dev-qemu") names;
        # The profiles that start from nonos-server (standard, server) carry
        # the nsh capsules by design; every other release profile refuses them.
        withoutServer = builtins.filter (p: !(builtins.elem "nonos-server" config.profiles.${p}.kernel)) release;
        carries = p: lib.all (f: builtins.elem f (config.resolve { profile = p; dev = true; }).enabled
          || builtins.elem f config.profiles.${p}.drop) [ "nonos-capsule-payment" "nonos-capsule-nox-settle" ];
      in
      assert lib.assertMsg (release != [ ] && !(lib.any (p: resolves (meter p false)) release))
        "config: a release profile resolved with nonos-capsule-payment, the meter";
      assert lib.assertMsg (lib.all (p: resolves (meter p true)) names)
        "config: a development twin refused nonos-capsule-payment, the meter";
      assert lib.assertMsg (lib.all carries names)
        "config: a development twin left out the meter or settle";
      assert lib.assertMsg (!(lib.any (f: lib.any (p: resolves (nsh p f false)) withoutServer) nshFeatures))
        "config: a release profile without nonos-server resolved with an nsh capsule";
      assert lib.assertMsg (lib.all (p: lib.all (f: resolves (nsh p f false)) nshFeatures) (builtins.filter (p: builtins.elem "nonos-server" config.profiles.${p}.kernel) release))
        "config: a nonos-server profile refused an nsh capsule";
      assert lib.assertMsg (!(lib.any (f: resolves (nsh "qemu" f false // { loader = "standard"; })) nshFeatures))
        "config: the qemu profile on a standard loader resolved with an nsh capsule";
      assert lib.assertMsg (lib.all (f: resolves (nsh "qemu" f true)) nshFeatures)
        "config: the qemu development twin refused an nsh capsule";
      assert lib.assertMsg (!(lib.any (f: lib.any (p: resolves (nsh p f false)) release) goFeatures))
        "config: a release profile resolved with a Go port capsule";
      assert lib.assertMsg (lib.all (f: resolves (nsh "dev" f false)) goFeatures)
        "config: the dev profile refused a Go port capsule";
      assert lib.assertMsg (!(resolves (nsh "selftest" "nonos-capsule-go-tests" false)))
        "config: the selftest profile resolved with nonos-capsule-go-tests";
      # No release profile resolves with a test-only feature; each its
      # development twin does (NKA-2026-146). The lab twin resolves only with
      # its [lab] settings named, so it is given some.
      assert lib.assertMsg (!(lib.any (f: lib.any (p: resolves (nsh p f false)) release) config.testOnlyFeatures))
        "config: a release profile resolved with a test-only feature";
      assert lib.assertMsg (lib.all (f: lib.all (p: resolves (nsh p f true // lib.optionalAttrs (p == "lab")
          { lab = { nic = "0000:00:03.0"; addr = "10.0.2.15"; nets = "10.0.2.0/24"; }; })) names) config.testOnlyFeatures)
        "config: a development twin refused a test-only feature";
      pkgs.writeText "config" (builtins.toJSON (map (p: (config.resolve (config.file // { profile = p; })).features) (builtins.attrNames config.profiles)));
    # Capsule serial output: the development twin of a profile keeps it, and no
    # profile a release loader boots may carry it. The last assertion is the
    # rule self-test: qemu, which keeps it, refused on a standard loader.
    profile-serial =
      let
        has = r: builtins.elem "capsule-serial-debug" r.enabled;
        proof = r: builtins.elem "nonos-capsule-proof-io" r.enabled;
        res = p: dev: config.resolve (config.file // { profile = p; inherit dev; });
        onStandard = config.resolve (config.file // { profile = "qemu"; dev = false; loader = "standard"; });
      in
      assert has (res "standard" true) && has (res "hardened" true);
      assert !(has (res "standard" false)) && !(has (res "hardened" false)) && !(has (res "airgapped" false));
      assert has (res "core" true) == has (res "core" false);
      assert lib.all (p: !(res p false).release || proof (res p false) == has (res p false)) (builtins.attrNames (removeAttrs config.profiles [ "lab" ]));
      assert !(builtins.tryEval (has onStandard)).success;
      pkgs.writeText "profile-serial" "a development twin keeps capsule serial output; a release loader never";
    # The development capsule features (capsules-dev.json): no release profile
    # builds one. standard, server and hardened each resolve as a release, and
    # each capsule with development features goes into them as make declares
    # it, a build other than its development twin; the lab server stream of
    # net.sockets is one of them (scripts/check_devnet_feature.py names it).
    dev-features-release =
      let
        release = [ "standard" "server" "hardened" ];
        res = p: config.resolve (config.file // { profile = p; dev = false; });
        withDev = map (r: r.slug) (builtins.filter (r: r.dev_cargo_features != "") (lib.importJSON ./capsules-dev.json));
        drv = set: slug: set.${slug}.drvPath;
        plain = p: slug: drv (image.capsuleSet (res p)) slug == drv capsules.bySlug slug;
      in
      assert lib.assertMsg (builtins.elem "net-sockets" withDev) "dev-features-release: net-sockets has no development features";
      assert lib.assertMsg (lib.all (p: (res p).release) release) "dev-features-release: a release profile resolved as a development image";
      assert lib.assertMsg (lib.all (s: drv capsules.bySlug s != drv capsules.bySlugDev s) withDev)
        "dev-features-release: a capsule's development twin is the build a release takes";
      assert lib.assertMsg (lib.all (p: lib.all (plain p) withDev) release)
        "dev-features-release: a release profile takes a development capsule build";
      pkgs.writeText "dev-features-release" "no release profile builds a development capsule feature";
  };

  # The determinism property, proved on Linux alone. A capsule is built twice in
  # the one sandbox from two different absolute roots (so the absolute path of
  # its ../libc path dependency differs, the R2 leak) and under two different
  # __CARGO_DEFAULT_LIB_METADATA values (the exact channel cargo folds the rustc
  # host triple through, so a stand-in foreign host, the R1 leak), then the two
  # ELFs are compared. With the nonos-rustc wrapper recomputing each crate
  # -C metadata from host- and path-neutral inputs, the two are byte-identical;
  # revert the wrapper (or set NONOS_RUSTC_NORMALIZE=0) and they differ, which
  # is how this check earns its keep.
  reproChecks =
    let
      dir = "userland/capsule_proof_io";
      capsuleSrc = src.crate dir [ "userland/x86_64-nonos-user.json" ];
      vendor = cargo.vendor {
        name = "repro-proof-io";
        lockFiles = [ (src.root + "/${dir}/Cargo.lock") ];
        buildStd = true;
      };
    in
    {
      repro-host-independence = pkgs.stdenvNoCC.mkDerivation {
        name = "repro-host-independence";
        src = capsuleSrc;
        nativeBuildInputs = [ pins.rust pins.python pins.llvm.clang-unwrapped pins.llvm.llvm pkgs.git ];
        dontConfigure = true;
        dontFixup = true;
        dontInstall = true;
        buildPhase = ''
          runHook preBuild
          export AR=llvm-ar RANLIB=llvm-ranlib
          # The property test of the wrapper, as a gate.
          python3 ${./nonos-rustc.py} --self-test
          ${cargo.setup vendor}

          # Build proof_io once in a given root, under a given stand-in host.
          buildone() {
            root="$1"; fakehost="$2"; dest="$3"
            rm -rf "$root"; mkdir -p "$root"
            cp -r ${capsuleSrc}/. "$root"/
            chmod -R u+w "$root"
            export NONOS_WORK="$root"
            export NONOS_RUSTC_IDS="$root/.nonos-rustc-ids"; mkdir -p "$NONOS_RUSTC_IDS"
            export CARGO_TARGET_DIR="$root/target"
            export __CARGO_DEFAULT_LIB_METADATA="$fakehost"
            ( cd "$root/${dir}" &&
              cargo build --frozen --release --target ../x86_64-nonos-user.json -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem )
            cp "$CARGO_TARGET_DIR/x86_64-nonos-user/release/proof_io" "$dest"
          }

          # Two roots of different names and lengths, two foreign host identities.
          buildone "$NIX_BUILD_TOP/repro-root-alpha-longer-path" \
            "nonos-stand-in-host-alpha-x86_64-unknown-linux-gnu" "$TMPDIR/a.elf"
          buildone "$NIX_BUILD_TOP/r2" \
            "nonos-stand-in-host-bravo-aarch64-apple-darwin" "$TMPDIR/b.elf"

          echo "a: $(sha256sum < $TMPDIR/a.elf)"
          echo "b: $(sha256sum < $TMPDIR/b.elf)"
          if ! cmp "$TMPDIR/a.elf" "$TMPDIR/b.elf"; then
            echo "repro-host-independence: the two builds are NOT byte-identical" >&2
            exit 1
          fi
          mkdir -p $out
          cp "$TMPDIR/a.elf" $out/proof_io
          runHook postBuild
        '';
      };
    };

  releaseChecks = import ./release-checks.nix { inherit pkgs lib pins src capsules config image artifacts; };
  # The builds only an image reached before (image-checks.nix).
  imageChecks = import ./image-checks.nix { inherit lib config capsules image; };
  others = proofChecks // cargoChecks // profileChecks // staticChecks // driftChecks // reproChecks // releaseChecks;
in
assert lib.assertMsg (builtins.intersectAttrs imageChecks others == { })
  "image-checks.nix names a check another set of checks already has: ${toString (builtins.attrNames (builtins.intersectAttrs imageChecks others))}";
others // imageChecks
