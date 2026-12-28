# Every capsule, one derivation each, from the catalogue make itself prints
# (capsules.json, kept in step by the capsule-catalogue check).
#
# A capsule builds exactly as nonos-mk/capsule.mk builds it: cargo build
# --release for x86_64-nonos-user with -Zbuild-std, from the capsule
# directory and its own lock. The prebuilt capsules (the crates.io tools and
# the Linux userland) take their binary from the rule that makes it.
{ pkgs, lib, pins, rustBuild, src, periodic, linuxUserland, busybox, packageMirror ? "", debMirror ? "", goStdSpec ? 1, libcxxTestPart ? "std/containers" }:
let
  catalogue = lib.importJSON ./capsules.json;
  userTarget = "x86_64-nonos-user";
  # The crates of every capsule, and the target it is built for.
  targetJson = "userland/${userTarget}.json";
  source = dir: src.crate dir [ targetJson ];

  # The standard library with the platform layer of NONOS applied, which the std
  # capsules (ripgrep, sd and the other crates.io tools) are built against.
  # toolchain/nonos-std/apply.sh patches a rustup sysroot in place; here it
  # patches a copy, so the pinned toolchain itself is never touched.
  mkRustStd = base: pkgs.runCommand "rust-nonos-std" { nativeBuildInputs = [ pins.python ]; } ''
    cp -a ${base} $out
    chmod -R u+w $out
    src=$(readlink -f ${base}/lib/rustlib/src)
    rm -rf $out/lib/rustlib/src
    cp -rL $src $out/lib/rustlib/src
    chmod -R u+w $out/lib/rustlib/src
    mkdir -p $TMPDIR/shim
    printf '#!/bin/sh\necho %s\n' "$out" > $TMPDIR/shim/rustup-sysroot
    cat > $TMPDIR/shim/rustup <<EOF
    #!/bin/sh
    exec $TMPDIR/shim/rustup-sysroot
    EOF
    chmod +x $TMPDIR/shim/*
    cp -r ${src.paths [ "toolchain/nonos-std" ]}/toolchain/nonos-std $TMPDIR/nonos-std
    chmod -R u+w $TMPDIR/nonos-std
    sed -i 's#^PY_BIN=/usr/bin/python3#PY_BIN=python3#' $TMPDIR/nonos-std/apply.sh
    PATH=$TMPDIR/shim:$PATH bash $TMPDIR/nonos-std/apply.sh
    # rustc finds its sysroot from the librustc_driver it loads, which is the
    # pinned those of toolchain, so the copy says where its own sysroot is, unless
    # the caller (cargo -Zbuild-std) already names one.
    mv $out/bin/rustc $out/bin/.rustc-unwrapped
    cat > $out/bin/rustc <<EOF
    #!${pkgs.runtimeShell}
    for a in "\$@"; do
      case "\$a" in --sysroot|--sysroot=*) exec $out/bin/.rustc-unwrapped "\$@" ;; esac
    done
    exec $out/bin/.rustc-unwrapped --sysroot $out "\$@"
    EOF
    chmod +x $out/bin/rustc
    [ "$($out/bin/rustc --print sysroot)" = "$out" ]
  '';
  rustStd = mkRustStd pins.rust;

  # A crate that compiles C for the capsule triple (the SIMD of blake3, in the
  # crypto and shield capsules) gets it from cc-rs, which takes the build
  # the compiler of the machine. An aarch64 Linux gcc cannot target x86_64, so there
  # the C compiler of the capsule triple is an x86_64 cross gcc. x86_64 Linux and
  # macOS build as they always have, so nothing changes there.
  nativeX86 = !(pkgs.stdenv.hostPlatform.isLinux && pkgs.stdenv.hostPlatform.isAarch64);
  x86Cc = pkgs.pkgsCross.gnu64.stdenv.cc;

  build =
    args:
    rustBuild ({
      buildStd = true;
      cc = false;
      nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm ]
        ++ lib.optional (!nativeX86) x86Cc;
      extra = {
        AR = "llvm-ar";
        RANLIB = "llvm-ranlib";
      } // lib.optionalAttrs (!nativeX86) {
        CC_x86_64_nonos_user = "${x86Cc}/bin/x86_64-unknown-linux-gnu-gcc";
      };
    } // args);

  # nonos_rt.o, the start object every std capsule links first.
  rt = build {
    name = "nonos-rt";
    src = source "toolchain/nonos-rt";
    lockFiles = [ (src.root + "/toolchain/nonos-rt/Cargo.lock") ];
    script = ''
      mkdir -p $out
      cd toolchain/nonos-rt
      cargo rustc --frozen --release --target ../../userland/${userTarget}.json \
        -Zbuild-std=core -- --emit obj=$out/nonos_rt.o
    '';
  };

  # std, alloc and core compiled for the NONOS target from the std of this tree,
  # with nonos_rt.o and the spec of the target beside them: the sysroot that
  # `nonos dev build` compiles against on the machine, where there is no
  # -Zbuild-std. Only the pinned nightly that built these can read them, which
  # is the rustc the device toolchain carries (rustNative, rust-native.nix).
  sysroot = build {
    name = "nonos-sysroot";
    src = source "toolchain/nonos-sysroot";
    lockFiles = [ (src.root + "/toolchain/nonos-sysroot/Cargo.lock") ];
    rust = rustStd;
    script = ''
      cd toolchain/nonos-sysroot
      cargo build --frozen --release --target ../../${targetJson} \
        -Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem \
        --config 'target.${userTarget}.rustflags=["-Clink-arg=${rt}/nonos_rt.o"]'
      lib=$out/lib/rustlib/${userTarget}/lib
      mkdir -p $lib
      # cargo leaves each of the crates of std in deps/ under two names, the same
      # bytes; rustc would see two candidates for one crate, so one is kept.
      for f in target/${userTarget}/release/deps/lib*.rlib; do
        crate=$(basename $f | sed 's/-[0-9a-f]*\.rlib$//')
        case "$crate" in libnonos_sysroot) continue ;; esac
        # A loop over the glob, as the builder bash runs with nullglob and
        # has no compgen: an ls of no match would list the directory instead.
        kept=
        for g in $lib/$crate-*.rlib; do [ -e "$g" ] && kept=1; done
        [ -n "$kept" ] || cp $f $lib/
      done
      n=$(ls $lib | grep -c '^libstd-[0-9a-f]*\.rlib$' || true)
      [ "$n" = 1 ] || { echo "nonos-sysroot: $n copies of std in $lib:"; ls $lib; exit 1; }
      # rustc names a target from the file name of its spec, and finds its sysroot
      # under lib/rustlib/<that name>, so the spec keeps the name of the target.
      cp ../../${targetJson} $out/lib/rustlib/${userTarget}/${userTarget}.json
      cp ${rt}/nonos_rt.o $out/lib/rustlib/${userTarget}/nonos_rt.o
    '';
  };

  # The market index and the model catalogue are signed by the market
  # operator, so the capsules embed the signed files a maintainer commits under
  # nonos-data/. Without them the capsules embed nothing, as make does without
  # the operator seed.
  signedInputs = ''
    mkdir -p target/market target/models
    if [ -f nonos-data/market/index.bin ]; then cp nonos-data/market/index.bin target/market/index.bin
    else : > target/market/index.bin; fi
    if [ -f nonos-data/models/catalogue.bin ]; then cp nonos-data/models/catalogue.bin target/models/catalogue.bin
    else : > target/models/catalogue.bin; fi
    # The commit the trust set was enrolled at, as a reuse build pins it, so
    # About and Settings name the same build from one enrollment to the next.
    # Only a capsule that reads NONOS_BUILD_SHA is given the file
    # (tools/nix/inputs.py, MARKERS), so a seal rebuilds only those.
    if [ -f nonos-data/trust/COMMIT ]; then export NONOS_BUILD_SHA=$(cat nonos-data/trust/COMMIT); fi
  '';

  # The standard library a capsule -Zbuild-std compiles depends only on its
  # release profile, the build-std crates and features, the toolchain and the
  # flags std is built with, never on the capsule: a crate with nothing in it
  # and that profile gets the same core, alloc and compiler_builtins, byte for
  # byte. So each such combination is built once, as a sysroot (12 for 148
  # capsules), and the capsules of it link against that instead of compiling
  # core and alloc again, each in its own derivation: 22.8 of capsule_vfs
  # 36.2 CPU-seconds (docs/contributing/build-budget.md). A capsule
  # crates no longer list core as a dependency, so its identity and its bytes
  # are not those of the -Zbuild-std build, and are the same on every build.
  # Off until the receipts are regenerated with it: on, every capsule bytes
  # change once (docs/release/next-seal.md).
  sharedStd = false;
  stdFlags = e: "--cfg curve25519_dalek_backend=\"serial\" -Zlocation-detail=none${lib.optionalString (lib.hasInfix "panic_unwind" e.build_std) " -Cpanic=unwind"}";
  releaseProfile = e: ((builtins.fromTOML (builtins.readFile (src.root + "/${e.dir}/Cargo.toml"))).profile or { }).release or { };
  tomlValue = v: if builtins.isString v then builtins.toJSON v else if builtins.isBool v then lib.boolToString v else toString v;
  stdKey = e: builtins.substring 0 16 (builtins.hashString "sha256" (builtins.toJSON {
    profile = releaseProfile e;
    inherit (e) build_std build_std_features needs_rt;
    flags = stdFlags e;
  }));
  stdSysroot = e: build {
    name = "nonos-capsule-std-${stdKey e}";
    src = src.paths [ targetJson ];
    lockFiles = [ ];
    rust = if e.needs_rt then rustStd else pins.rust;
    script = ''
      mkdir -p crate/src
      cd crate
      cat > Cargo.toml <<'EOF'
      [package]
      name = "nonos_capsule_std"
      version = "0.0.0"
      edition = "2021"

      [profile.release]
      ${lib.concatStrings (lib.mapAttrsToList (k: v: "${k} = ${tomlValue v}\n") (releaseProfile e))}
      EOF
      printf 'version = 4\n\n[[package]]\nname = "nonos_capsule_std"\nversion = "0.0.0"\n' > Cargo.lock
      printf '#![no_std]\n' > src/lib.rs
      export RUSTFLAGS='${stdFlags e}'
      cargo build --frozen --release --lib --target ../${targetJson} \
        -Zbuild-std=${e.build_std} \
        ${lib.optionalString (e.build_std_features != "") "-Zbuild-std-features=${e.build_std_features}"}
      # rustc finds the target libraries under the sysroot, and its host
      # tools (rust-lld) there too, so the rustlib of the toolchain is linked
      # beside those of the target.
      mkdir -p $out/lib/rustlib
      for d in $(rustc --print sysroot)/lib/rustlib/*; do ln -s "$d" $out/lib/rustlib/; done
      lib=$out/lib/rustlib/${userTarget}/lib
      mkdir -p $lib
      for f in target/${userTarget}/release/deps/lib*.rlib; do
        crate=$(basename $f | sed 's/-[0-9a-f]*\.rlib$//')
        case "$crate" in libnonos_capsule_std) continue ;; esac
        kept=
        for g in $lib/$crate-*.rlib; do [ -e "$g" ] && kept=1; done
        [ -n "$kept" ] || cp $f $lib/
      done
    '';
  };
  stdSysroots = lib.listToAttrs (map (e: lib.nameValuePair (stdKey e) (stdSysroot e)) (lib.filter (e: e.prebuilt == "") catalogue));
  sysrootOf = e: stdSysroots.${stdKey e};

  compiled =
    e:
    let
      unwinds = lib.hasInfix "panic_unwind" e.build_std;
    in
    build {
      name = "nonos-capsule-${e.slug}${e.suffix or ""}";
      src = source e.dir;
      lockFiles = [ (src.root + "/${e.dir}/Cargo.lock") ];
      rust = if e.needs_rt then rustStd else pins.rust;
      # make also gives linux and linux_box NONOS_LINUX_GUEST_POLICIES, the
      # test guests of userland/linux_guests bound by BLAKE3 with a box of
      # every service (GuestPolicies.mk). This build leaves it unset on
      # purpose: the flake builds no test guest and no image that carries
      # one, and a capsule it builds can ship, so its vendor table binds the
      # programs of policies.txt alone.
      script = ''
        # The capsule C (QuickJS, minimp3) asks for "clang" by name. On macOS
        # the first clang is the stdenv wrapper, which adds host flags, so the
        # same C compiled to different code there than on Linux and the
        # capsule was not reproducible across hosts. Put the unwrapped one
        # first, as the bootloader build does (image.nix).
        export PATH=${pins.llvm.clang-unwrapped}/bin:$PATH
        ${signedInputs}
        ${lib.optionalString (e.slug == "linux") ''
          # The personality built-in BusyBox, built from source here; the
          # committed guests/busybox.elf is the same bytes, for make.
          cp ${busybox}/busybox ${e.dir}/guests/busybox.elf
          # The vendor programs its policies.txt binds, by their BLAKE3, as
          # userland/linux_userland/Policies.mk points make at them.
          export NONOS_LINUX_USERLAND=${linuxUserland}${lib.optionalString (packageMirror != "") ''

          # The NONOS package mirror in-tree tools install from (nonos.toml).
          export NONOS_PACKAGE_MIRROR=${packageMirror}''}${lib.optionalString (debMirror != "") ''

          # The Debian archive Debian-family listings install from (nonos.toml
          # linux_debian): those of Kali, the one the catalogue lists from and whose
          # key the personality pins (build.rs NONOS_DEB_KEYRING).
          export NONOS_DEB_MIRROR=${debMirror}
          export NONOS_DEB_HOST=${lib.head (lib.splitString ":" debMirror)}
          export NONOS_DEB_ROOT=/kali
          export NONOS_DEB_SUITE=kali-rolling
          export NONOS_DEB_COMPONENTS=main
          # Kali's dated archive, which keeps every file of its quarterly
          # snapshots: a listing's pinned .debs are asked of it first
          # (install/deb/pools.rs), since the mirror drops them within weeks.
          export NONOS_DEB_KEPT=old.kali.org:80''}
        ''}
        ${lib.optionalString (e.slug == "linux_box") ''
          # The box is the personality's own tree and binds the same vendor
          # programs (userland/linux_userland/Policies.mk).
          export NONOS_LINUX_USERLAND=${linuxUserland}
        ''}
        ${lib.optionalString (e.slug == "shield" || e.slug == "shield-vectors") ''
          # The periodic cache the prover proves from, embedded in the capsule.
          export NONOS_PERIODIC_CACHE=${periodic}/periodic.top
        ''}
        cd ${e.dir}
        # Pin the backend of curve25519-dalek. Left to choose, it reads the BUILD
        # host CPU and takes an AVX/SIMD backend on an x86 host and the serial
        # one on aarch64, so the same capsule came out with different bytes on a
        # Linux runner than on a macOS one and `reproducible / compare` failed.
        # The kernel and image builds already pin serial (mk/20-build.mk,
        # image.nix); the capsule build must match so the artifact is the same
        # on any host. Inert for capsules that do not pull curve25519.
        # -Zlocation-detail=none keeps source paths out of panic locations
        #, as the make build does (nonos-mk/capsule.mk).
        # A capsule whose build-std names panic_unwind unwinds: compiled so,
        # and linked with the .eh_frame_hdr table the std PAL hands the
        # unwinder (toolchain/nonos-std/sys/pal/nonos/unwind.rs), as
        # nonos-mk/capsule.mk does.
        export RUSTFLAGS='--cfg curve25519_dalek_backend="serial" -Zlocation-detail=none${lib.optionalString e.needs_rt " -Clink-arg=${rt}/nonos_rt.o"}${lib.optionalString unwinds " -Cpanic=unwind -Clink-arg=--eh-frame-hdr"}${lib.optionalString sharedStd " --sysroot ${sysrootOf e}"}'
        # A libtest harness capsule (CAPSULE_TEST_HARNESS) compiles its binary
        # with rustc --test, as nonos-mk/capsule.mk does; the field is absent
        # from every other row, so their entries are unchanged.
        cargo ${if e.test_harness or false then "rustc --bin ${e.bin}" else "build"} \
          --frozen --release --target ../${userTarget}.json \
          ${lib.optionalString (e.cargo_features != "") "--features ${e.cargo_features}"} \
          ${lib.optionalString (!sharedStd) "-Zbuild-std=${e.build_std}"} \
          ${lib.optionalString (!sharedStd && e.build_std_features != "") "-Zbuild-std-features=${e.build_std_features}"} \
          ${lib.optionalString (e.test_harness or false) "-- --test${lib.optionalString (!unwinds) " -Zpanic-abort-tests"}"}
        mkdir -p $out
        cp target/${e.target}/release/${e.bin} $out/${e.bin}
      '';
    };

  # The crates.io tools, unmodified, built through the std platform layer from
  # the source vendored under userland/upstream-src (ripgrep from its crate,
  # with its lock replaced by tools/nix/locks/ripgrep-14.1.1.Cargo.lock, the
  # published one with advisory fixes). The make rules install these with
  # `cargo install`; --locked here holds every dependency to the lock.
  toolFeatures = {
    grex = "--no-default-features --features cli";
    tokei = "--no-default-features --features cli";
  };
  rdrandTools = [ "grex" "dotenv-linter" "pastel" "jsonxf" "tokei" "huniq" "csview" ];

  ripgrepPin = {
    name = "ripgrep-14.1.1.crate";
    url = "https://static.crates.io/crates/ripgrep/ripgrep-14.1.1.crate";
    sha256 = "f77b8032dc584527975f34aa5a897d0ef5a785573fda778771a614ff9da501d9";
  };
  ripgrepCrate = pkgs.fetchurl ripgrepPin;

  # The Go toolchain with the NONOS port (userland/nonos_go): the go1.27.5
  # release source, its sha256 as go.dev/dl publishes it, with the port
  # patches, bootstrapped by nixpkgs' Go 1.26. It builds programs for
  # GOOS=nonos GOARCH=amd64 as static PIE capsules.
  goSrcTarball = pkgs.fetchurl {
    url = "https://go.dev/dl/go1.27.5.src.tar.gz";
    sha256 = "72b8bac669666b1a72706f0703babf8936f316183afd4cdc479adb2a59b34779";
  };
  goNonos = pkgs.stdenvNoCC.mkDerivation {
    name = "nonos-go-1.27.5";
    src = src.paths [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_go" "tools/nonos-native-check" "tools/nonos_native_check" ];
    nativeBuildInputs = [ pkgs.go_1_26 pkgs.gnupatch pkgs.gawk pins.llvm.llvm ];
    dontConfigure = true;
    buildPhase = ''
      export HOME=$TMPDIR
      GOROOT_BOOTSTRAP=${pkgs.go_1_26}/share/go GO_SRC_TARBALL=${goSrcTarball} \
        bash userland/nonos_go/build.sh $TMPDIR/nonos_go
    '';
    installPhase = ''
      cp -r $TMPDIR/nonos_go/go $out
    '';
    dontFixup = true;
  };

  # The test binaries of the Go standard library for NONOS, with each package
  # directory zipped beside its binary and an index of both
  # (userland/nonos_go/gotests.py); a development image carries a batch of
  # them for the go_tests capsule to run, and the time zone database the
  # tests load through ZONEINFO.
  goStdTests = pkgs.stdenvNoCC.mkDerivation {
    name = "nonos-go-std-tests";
    src = src.paths [ "userland/nonos_go/gotests.py" ];
    nativeBuildInputs = [ pins.python ];
    dontConfigure = true;
    buildPhase = ''
      export HOME=$TMPDIR GOCACHE=$TMPDIR/cache
      python3 -I userland/nonos_go/gotests.py build ${goNonos}/bin/go $TMPDIR/std-tests
    '';
    installPhase = ''
      cp -r $TMPDIR/std-tests $out
      cp ${goNonos}/lib/time/zoneinfo.zip $out/zoneinfo.zip
    '';
    dontFixup = true;
  };

  # go-std, the batches [store] go_std names (go-std.nix).
  goStdSet = import ./go-std.nix { inherit pkgs lib pins src goNonos; spec = goStdSpec; };
  goStd = goStdSet.mk goStdSet.first;

  upstreamTool =
    { tool, dir, lock, features ? "", rdrand ? false }:
    build {
      name = "nonos-upstream-${tool}";
      # the crate of the ripgrep is unpacked in the build; the others are in the tree.
      src = if tool == "rg" then src.paths [ ".cargo" targetJson ] else source dir;
      lockFiles = [ lock ];
      rust = rustStd;
      script = ''
        ${lib.optionalString (tool == "rg") ''
          mkdir -p ${dir}
          tar xzf ${ripgrepCrate} -C ${dir} --strip-components=1
          cp ${lock} ${dir}/Cargo.lock
        ''}
        export RUSTFLAGS='-Zlocation-detail=none -Clink-arg=${rt}/nonos_rt.o${lib.optionalString rdrand " --cfg getrandom_backend=\"rdrand\""}'
        # One codegen unit, as make builds them (mk/20-build.mk): fat LTO over
        # several units merges them in the order the threads finish.
        export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
        cd ${dir}
        cargo install --frozen --path . ${features} \
          --target $NIX_BUILD_TOP/source/userland/${userTarget}.json \
          -Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem \
          --root $out --no-track --bin ${tool}
      '';
    };

  # Native C programs: the NONOS C library (userland/nonos_musl, musl with its
  # Linux system-call layer replaced) built from nixpkgs' own musl source, and
  # the programs built against it, here the libc-test conformance suite.
  libcTestPin = {
    url = "https://repo.or.cz/libc-test.git";
    rev = "63e36e934e8f2bedf645303a90b64098e2af6c8f";
    hash = "sha256-6oaoIwCFRxcPh2xZrexpU7epIGG5AOAsRzg4gCc8mvQ=";
  };
  libcTestSrc = pkgs.fetchgit libcTestPin;
  libcTest = pkgs.stdenvNoCC.mkDerivation {
    name = "nonos-upstream-libc-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake ];
    dontConfigure = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      LIBC_TEST_CC=$TMPDIR/musl/nonos-cc OBJCOPY=llvm-objcopy \
        bash userland/nonos_musl/test/build-libc-test.sh ${libcTestSrc} $TMPDIR/lt
    '';
    installPhase = ''
      mkdir -p $out/bin
      cp $TMPDIR/lt/libc-test $out/bin/libc-test
    '';
  };

  # compiler-rt builtins for x86_64 Linux, the generic and 80-bit sources
  # its own CMakeLists names, compiled by the pinned clang on whatever host
  # builds. nixpkgs' compiler-rt is built for the build host, so a darwin
  # host carries no Linux archive at all: nonos-cc found no NONOS_RT there
  # and the decimal module of CPython linked with __udivti3 and __umodti3
  # undefined. Built here the same way on every host, so the interpreter is
  # the same bytes on each, as the reproducible lane compares. The rule is
  # tools/nonos_builtins/build.sh: half floats in the _Float16 ABI, as the
  # CMakeLists of compiler-rt builds them, and test_half.py beside it probes
  # the archive it makes.
  linuxBuiltins = pkgs.runCommand "nonos-compiler-rt-builtins-x86_64" {
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm ];
  } ''
    b=${pins.llvm.compiler-rt.src}/compiler-rt/lib/builtins
    bash ${src.paths [ "tools/nonos_builtins/build.sh" ]}/tools/nonos_builtins/build.sh $b x86_64 $out/lib/libclang_rt.builtins-x86_64.a
  '';

  # CPython 3.14 for NONOS (userland/nonos_cpython) on the same C library:
  # every source is the tarball build.sh pins, checked against the same
  # sha256, and the python of the build machine is nixpkgs' 3.14 (build.sh takes
  # any of the same major.minor). The standard library comes out beside the
  # interpreter, in lib/, for the image store (mk/40-boot-disk.mk). nonos-cc links
  # compiler-rt builtins from NONOS_RT: clang-unwrapped ships none, and
  # The decimal module of CPython needs the 128-bit division helpers, which
  # linuxBuiltins provides on every build host.
  cpythonTarball = name: url: sha256: { ${name} = pkgs.fetchurl { inherit url sha256; }; };
  # The same pins, by the name of each source, for the bill of materials.
  cpythonPins = builtins.mapAttrs (_: f: { url = builtins.head f.urls; hash = f.outputHash; })
    (builtins.intersectAttrs cpythonSources cpython);
  cpythonSources = {
    CPYTHON_TARBALL = "Python"; ZLIB_TARBALL = "zlib"; OPENSSL_TARBALL = "openssl"; SQLITE_TARBALL = "sqlite";
    LIBFFI_TARBALL = "libffi"; XZ_TARBALL = "xz"; SETUPTOOLS_WHEEL = "setuptools";
  };
  cpython = pkgs.stdenv.mkDerivation ({
    name = "nonos-upstream-cpython";
    # A NONOS executable: no strip or ELF rewriting beyond what build.sh does.
    dontFixup = true;
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_cpython" "tools/nonos-python-stdlib-zip" "tools/nonos-native-check" "tools/nonos_native_check" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake
      pkgs.perl pkgs.xz pkgs.gzip pkgs.gnupatch pkgs.python314 pkgs.tcl ];
    dontConfigure = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
      NONOS_CC=$TMPDIR/musl/nonos-cc HOST_PYTHON=${pkgs.python314}/bin/python3.14 JOBS=$NIX_BUILD_CORES \
        bash userland/nonos_cpython/build.sh $TMPDIR/py
    '';
    installPhase = ''
      mkdir -p $out/bin $out/lib/python3.14/lib-dynload
      cp $TMPDIR/py/bin/cpython $out/bin/cpython
      cp $TMPDIR/py/lib/python314.zip $out/lib/python314.zip
      cp $TMPDIR/py/lib/python3.14/os.py $TMPDIR/py/lib/python3.14/build-details.json $out/lib/python3.14/
      cp $TMPDIR/py/lib/python3.14/lib-dynload/README $out/lib/python3.14/lib-dynload/README
      # pip offline: its wheel and setuptools (for the packages drive), the .pth that puts it
      # on the path, nopkg stand-in for a machine with no drive, pip.conf.
      mkdir -p $out/lib/python3.14/wheels $out/lib/python3.14/site-packages
      cp $TMPDIR/py/lib/python3.14/wheels/*.whl $out/lib/python3.14/wheels/
      cp -r $TMPDIR/py/lib/python3.14/nopkg $out/lib/python3.14/nopkg
      cp $TMPDIR/py/lib/python3.14/site-packages/pip.pth $out/lib/python3.14/site-packages/
      cp $TMPDIR/py/pip.conf $out/pip.conf
      # The test suite and its runner, for nonos.toml [store] cpython_tests.
      cp $TMPDIR/py/lib/python314-tests.zip $TMPDIR/py/lib/nonos_regrtest.py \
        $TMPDIR/py/lib/nonos-regrtest.pth $out/lib/
    '';
  }
  // cpythonTarball "CPYTHON_TARBALL" "https://www.python.org/ftp/python/3.14.11/Python-3.14.11.tar.xz" "700b6544c39dab58dcde2d9358e77a3408995aa1bf9fa6eb51105432fe4e6335"
  // cpythonTarball "ZLIB_TARBALL" "https://github.com/madler/zlib/releases/download/v1.3.1/zlib-1.3.1.tar.gz" "9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23"
  // cpythonTarball "OPENSSL_TARBALL" "https://github.com/openssl/openssl/releases/download/openssl-3.5.10/openssl-3.5.10.tar.gz" "809c73022dfbda5dc7c6c6908cb838d59cbbace61c02f4e6b5cbf0b3c456ca03"
  // cpythonTarball "SQLITE_TARBALL" "https://www.sqlite.org/2025/sqlite-autoconf-3500400.tar.gz" "a3db587a1b92ee5ddac2f66b3edb41b26f9c867275782d46c3a088977d6a5b18"
  // cpythonTarball "LIBFFI_TARBALL" "https://github.com/libffi/libffi/releases/download/v3.5.2/libffi-3.5.2.tar.gz" "f3a3082a23b37c293a4fcd1053147b371f2ff91fa7ea1b2a52e335676bac82dc"
  // cpythonTarball "XZ_TARBALL" "https://github.com/tukaani-project/xz/releases/download/v5.8.1/xz-5.8.1.tar.gz" "507825b599356c10dca1cd720c9d0d0c9d5400b9de300af00e4d1ea150795543"
  // cpythonTarball "BZIP2_TARBALL" "https://sourceware.org/pub/bzip2/bzip2-1.0.8.tar.gz" "ab5a03176ee106d3f0fa90e381da478ddae405918153cca248e682cd0c4a2269"
  // cpythonTarball "ZSTD_TARBALL" "https://github.com/meta/zstd/releases/download/v1.5.7/zstd-1.5.7.tar.gz" "eb33e51f49a15e023950cd7825ca74a4a2b43db8354825ac24fc1b7ee09e6fa3"
  // cpythonTarball "SETUPTOOLS_WHEEL" "https://files.pythonhosted.org/packages/ef/55/6dc6d6bb953bdfc52519a0059592c52b6e3b8ad51cf8256dffceb55b0610/setuptools-84.2.1-py3-none-any.whl" "ca140b45d5325a9478f880e351484f62fef15f336462e449ca0c03c873d589c2");

  # The WebAssembly core spec suite at the commit userland/nonos_wasm/spec/run.sh
  # pins, as the one file a development store carries for wasm_spec
  # ([store] wasm_spec): every core/*.json and each module one loads.
  wasmSpecSuite = pkgs.fetchFromGitHub {
    owner = "wasm3"; repo = "wasm-core-testsuite"; rev = "e7bc24f073abb209d28832ce3ebd49b35d8aa7a3";
    hash = "sha256-Yugdpj0jd0za16GOOppj3V2PuR84hkWFu9yMUHvG2S0=";
  };
  wasmSpecBundle = pkgs.runCommand "nonos-wasm-spec-bundle" {
    src = src.paths [ "tools/nonos_wasm_spec" ];
    nativeBuildInputs = [ pins.python ];
  } ''
    # The tool writes a .part file beside its output and renames it. Beside
    # $out is the store itself, which a macOS build may not write; the build
    # directory is the build's own.
    cd $src/tools && PYTHONDONTWRITEBYTECODE=1 python3 -m nonos_wasm_spec bundle ${wasmSpecSuite}/core $TMPDIR/bundle
    mv $TMPDIR/bundle $out
  '';

  # QuickJS-ng v0.15.1, the files userland/nonos_js/test262/build.sh pins,
  # each under the sha256 that script holds it to.
  test262Src = let
    rel = "https://github.com/quickjs-ng/quickjs/releases/download/v0.15.1";
    tag = "https://raw.githubusercontent.com/quickjs-ng/quickjs/v0.15.1";
    get = url: sha256: pkgs.fetchurl { inherit url sha256; };
  in pkgs.linkFarm "nonos-test262-src" ([
    { name = "quickjs-amalgam.zip"; path = get "${rel}/quickjs-amalgam.zip" "d4dbf9cbf7a855c790d3c4c468ac45b00371d56fd8ae26e1aaa1d336efc589d8"; }
    { name = "run-test262.c"; path = get "${tag}/run-test262.c" "6e9678dbf1ffcd0ca3d3561e7b950259d9273e9e833747e5ae56d35fb61ded26"; }
    { name = "test262.conf"; path = get "${tag}/test262.conf" "20bb96542cf064b0eb01039f2a178c6d58b0b713f2b012585195c777b8e8b2d9"; }
    { name = "cutils.h"; path = get "${tag}/cutils.h" "b93331edd1bf86e1c0b516657d0b16b95bba5f24d799d9824df16f903173b5c2"; }
    { name = "list.h"; path = get "${tag}/list.h" "cb6e24e8ee54bccdd66234fe54cd702d1160b9841db2b9b9adeb5003afe301d5"; }
    { name = "quickjs-c-atomics.h"; path = get "${tag}/quickjs-c-atomics.h" "29883c742a5c512278fce54d19b1b9af949006e1d7dfc9ffa2e0946b184d8c5c"; }
  ] ++ qjsSuite);
  # The suite of QuickJS-ng the runner carries, each file under the sha256
  # userland/nonos_js/test262/qjs-tests.txt names, where qjs-suite.sh looks.
  qjsSuite = let
    tag = "https://raw.githubusercontent.com/quickjs-ng/quickjs/v0.15.1";
    lines = lib.filter (l: l != "" && !(lib.hasPrefix "#" l))
      (lib.splitString "\n" (builtins.readFile (src.root + "/userland/nonos_js/test262/qjs-tests.txt")));
    entry = l: let w = lib.filter (x: x != "") (lib.splitString " " l); in
      { name = "qjs/${lib.elemAt w 1}"; path = pkgs.fetchurl { url = "${tag}/${lib.elemAt w 1}"; sha256 = lib.elemAt w 0; }; };
  in map entry lines;

  # LLVM 21.1.8, the tarball userland/nonos_libcxx/build.sh pins and checks.
  llvmProjectTarball = pkgs.fetchurl {
    url = "https://github.com/llvm/llvm-project/releases/download/llvmorg-21.1.8/llvm-project-21.1.8.src.tar.xz";
    sha256 = "4633a23617fa31a3ea51242586ea7fb1da7140e426bd62fc164261fe036aa142";
  };

  # One std/ part of the libc++ tests as one program (userland/capsule_libcxx_test):
  # the C library, libc++ on it, then build-libcxx-test.sh with ONLY. All of std/
  # makes about 250 MB of programs, std/containers alone 77 MB, so an image
  # carries one part: [store] libcxx_test in nonos.toml, std/containers unless
  # set. Only a plain directory name is taken, as it lands in the build script.
  libcxxPart =
    if builtins.match "std/[A-Za-z0-9._]+" libcxxTestPart != null then libcxxTestPart
    else throw "nonos.toml: [store] libcxx_test = \"${libcxxTestPart}\" is not one std/ directory of the libc++ tests";
  # The nm and objcopy of a Mac read Mach-O alone; there LLVM's read the ELF
  # objects of the cases (prepare-case-object.sh). Inline, so the script of
  # a Linux build is the same text.
  darwinCaseTools = lib.optionalString pkgs.stdenv.hostPlatform.isDarwin "\n      export NM=llvm-nm OBJCOPY=llvm-objcopy";
  # binutils gives the nm and objcopy that prepare-case-object.sh isolates
  # each case with; stdenvNoCC has neither.
  libcxxTest = pkgs.stdenvNoCC.mkDerivation {
    name = "nonos-upstream-libcxx-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_libcxx" "tools/nonos_libcxx_tests" "tools/nonos-native-check" "tools/nonos_native_check" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils pins.cmake pkgs.ninja pkgs.gnumake pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
      mkdir -p $TMPDIR/dl && ln -s ${llvmProjectTarball} $TMPDIR/dl/llvm-project-21.1.8.src.tar.xz
      LLVM_DL=$TMPDIR/dl NONOS_SYSROOT=$TMPDIR/musl/sysroot bash userland/nonos_libcxx/build.sh $TMPDIR/cxx x86_64${darwinCaseTools}
      TEST_CXX=$TMPDIR/cxx/nonos-c++ TEST_CC=$TMPDIR/musl/nonos-cc ONLY=${libcxxPart} \
        bash userland/nonos_libcxx/test/build-libcxx-test.sh $TMPDIR/cxx/src/libcxx $TMPDIR/lt
    '';
    installPhase = "install -D -m 0755 $TMPDIR/lt/libcxx-test $out/bin/libcxx-test";
  };

  # Zig 0.17.1, the release tools/nonos_zig/pins.py pins for each build
  # machine and checks. The one this machine runs is taken; both emit the
  # same machine code for NONOS. A machine with neither takes the x86_64-linux
  # one, and the build refuses it by name.
  zigReleases = {
    x86_64-linux = pkgs.fetchurl {
      url = "https://ziglang.org/download/0.17.1/zig-x86_64-linux-0.17.1.tar.xz";
      sha256 = "3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a";
    };
    aarch64-macos = pkgs.fetchurl {
      url = "https://ziglang.org/download/0.17.1/zig-aarch64-macos-0.17.1.tar.xz";
      sha256 = "75f1bc7a1e9852f17ec9a0c1895f767c4ec56d46bc8a834920eece1d0359dd8d";
    };
  };
  zigHost =
    if pkgs.stdenv.hostPlatform.isDarwin && pkgs.stdenv.hostPlatform.isAarch64 then "aarch64-macos" else "x86_64-linux";
  zigTarball = zigReleases.${zigHost};

  # Zig std checks over the NONOS C library (userland/capsule_zig_test): the C
  # library, the Zig toolchain on it, then the program through nonos-zig.
  zigTest = pkgs.stdenvNoCC.mkDerivation {
    name = "nonos-upstream-zig-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_zig" "userland/capsule_zig_test"
                      "tools/nonos_zig" "tools/nonos_rust_musl" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils pkgs.gnumake pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      mkdir -p $TMPDIR/dl && ln -s ${zigTarball} $TMPDIR/dl/zig-${zigHost}-0.17.1.tar.xz
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl bash userland/nonos_zig/build.sh $TMPDIR/zig
      $TMPDIR/zig/nonos-zig userland/capsule_zig_test/src/zig_test.zig -o $TMPDIR/zig-test
    '';
    installPhase = "install -D -m 0755 $TMPDIR/zig-test $out/bin/zig-test";
  };

  # The source release of the same Zig, whose library carries the std tests
  # (tools/nonos_zig/pins.py pins and checks it).
  zigSrcTarball = pkgs.fetchurl {
    url = "https://ziglang.org/download/0.17.1/zig-0.17.1.tar.xz";
    sha256 = "1e89bf06610b769a8c77676c6c8d54b093a0db60f4891f2f91014829012f0e24";
  };

  # The Zig std suite on the NONOS C library (userland/capsule_zig_std): the C
  # library, then the suite, kept only once check-built.sh holds it.
  zigStd = pkgs.stdenvNoCC.mkDerivation {
    name = "nonos-upstream-zig-std";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_zig" "tools/nonos_zig" "tools/nonos_rust_musl" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils pkgs.file pkgs.gnumake pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      mkdir -p $TMPDIR/dl
      ln -s ${zigTarball} $TMPDIR/dl/zig-${zigHost}-0.17.1.tar.xz
      ln -s ${zigSrcTarball} $TMPDIR/dl/zig-0.17.1.tar.xz
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl bash userland/nonos_zig/std/build.sh $TMPDIR/std nonos
    '';
    installPhase = "install -D -m 0755 $TMPDIR/std/zig-std $out/bin/zig-std";
  };

  # Lua 5.5.1 and its official test suite, the two tarballs tools/nonos_lua/pins.py
  # pins and checks.
  luaTarball = pkgs.fetchurl {
    url = "https://www.lua.org/ftp/lua-5.5.1.tar.gz";
    sha256 = "1c4b4068d67061f2a2231ad2b5422e77acea1487ea9890f6320af614f4373dce";
  };
  luaTestsTarball = pkgs.fetchurl {
    url = "https://www.lua.org/tests/lua-5.5.1-tests.tar.gz";
    sha256 = "da07b543872dc0bb2ff12aabd0c248578d78df3eb6b67efdc537a46d455c7f31";
  };

  # Lua with its test suite carried inside, on the NONOS C library
  # (userland/capsule_lua_test): the C library, then Lua and the runner, kept
  # only once check-built.sh holds the program.
  luaTest = pkgs.stdenvNoCC.mkDerivation {
    name = "nonos-upstream-lua-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_lua" "tools/nonos_lua" "tools/nonos_zig" "tools/nonos_rust_musl" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils pkgs.file pkgs.gnumake pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      mkdir -p $TMPDIR/dl
      ln -s ${luaTarball} $TMPDIR/dl/lua-5.5.1.tar.gz
      ln -s ${luaTestsTarball} $TMPDIR/dl/lua-5.5.1-tests.tar.gz
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl bash userland/nonos_lua/build.sh $TMPDIR/lua
    '';
    installPhase = "install -D -m 0755 $TMPDIR/lua/lua-test $out/bin/lua-test";
  };

  # CRuby 4.0.9, the tarball tools/nonos_ruby/pins.py pins and checks.
  rubyTarball = pkgs.fetchurl {
    url = "https://cache.ruby-lang.org/pub/ruby/4.0/ruby-4.0.9.tar.xz";
    sha256 = "a8057adb39f51ad6dc3106237504c93dd792bb515837b4fe7817ae21ed7e51f4";
  };

  # CRuby with its tests carried inside, on the NONOS C library
  # (userland/capsule_ruby_test): the C library, then CRuby (build.sh builds
  # the ruby of the build machine it needs from the same tarball, with the
  # C compiler of stdenv, and the NONOS one with nonos-ruby-cc), then
  # ruby-test from that build. binutils gives the objdump nonos-ruby-cc reads
  # each object with and the readelf suite/build.sh checks the program with.
  rubyTest = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-ruby-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_ruby" "tools/nonos_ruby" "tools/nonos_rust_musl" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils pkgs.gnumake
      pkgs.gnupatch pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
      mkdir -p $TMPDIR/dl && ln -s ${rubyTarball} $TMPDIR/dl/ruby-4.0.9.tar.xz
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl JOBS=$NIX_BUILD_CORES \
        bash userland/nonos_ruby/build.sh $TMPDIR/ruby
      bash userland/nonos_ruby/suite/build.sh $TMPDIR/ruby
    '';
    installPhase = "install -D -m 0755 $TMPDIR/ruby/bin/ruby-test $out/bin/ruby-test";
  };

  # Perl 5.42.3, the tarball tools/nonos_perl/source.py pins and checks.
  perlTarball = pkgs.fetchurl {
    url = "https://www.cpan.org/src/5.0/perl-5.42.3.tar.xz";
    sha256 = "c9387e1473a1866935cb047ece7c2e0a80767a3acdecb79d4a375f8a95970ddc";
  };

  # Perl with chosen files of its tests carried inside, on the NONOS C
  # library (userland/capsule_perl_test): the C library, then perl
  # (build.sh builds the perl of the build machine the cross build needs,
  # over the stock musl of the same tarball, and the NONOS one with
  # nonos-cc), then perl-test from that build, kept only once
  # nonos-native-check holds it.
  perlTest = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-perl-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_perl" "userland/nonos_lua/test/host-musl.sh"
      "userland/nonos_ruby/suite/unpack.h" "tools/nonos_perl" "tools/nonos_ruby" "tools/nonos_rust_musl"
      "tools/nonos-native-check" "tools/nonos_native_check" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a MUSL_TARBALL=${pkgs.musl.src}
      mkdir -p $TMPDIR/dl && ln -s ${perlTarball} $TMPDIR/dl/perl-5.42.3.tar.xz
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl NONOS_PERL_HOST=$TMPDIR/perl-host \
        JOBS=$NIX_BUILD_CORES bash userland/nonos_perl/build.sh $TMPDIR/perl
      NONOS_MUSL=$TMPDIR/musl bash userland/nonos_perl/suite/build.sh $TMPDIR/perl
    '';
    installPhase = "install -D -m 0755 $TMPDIR/perl/bin/perl-test $out/bin/perl-test";
  };

  # PHP 8.4.28, the tarball tools/nonos_php/source.py pins and checks, and
  # zlib 1.3.1, the one tools/nonos_java/pins.py pins, which source.py takes.
  phpTarball = pkgs.fetchurl {
    url = "https://www.php.net/distributions/php-8.4.28.tar.xz";
    sha256 = "0c8ec360e5dd8154f270b2fd50cd44ecc824e6ee39c85f911312b80d4daecd72";
  };
  phpZlibTarball = pkgs.fetchurl {
    url = "https://zlib.net/fossils/zlib-1.3.1.tar.gz";
    sha256 = "9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23";
  };

  # PHP with chosen tests of its source tree carried inside, on the NONOS C
  # library (userland/capsule_php_test): the C library, then zlib and php
  # cross built with nonos-cc (build.sh keeps them only once
  # nonos-native-check holds every object and the program), then php-test
  # from that build.
  phpTest = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-php-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_php" "userland/nonos_perl/suite"
      "userland/nonos_ruby/suite/unpack.h" "tools/nonos_php" "tools/nonos_java" "tools/nonos_ruby"
      "tools/nonos_rust_musl" "tools/nonos-native-check" "tools/nonos_native_check" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
      mkdir -p $TMPDIR/dl && ln -s ${phpTarball} $TMPDIR/dl/php-8.4.28.tar.xz
      ln -s ${phpZlibTarball} $TMPDIR/dl/zlib-1.3.1.tar.gz
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl JOBS=$NIX_BUILD_CORES \
        bash userland/nonos_php/build.sh $TMPDIR/php
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl bash userland/nonos_php/suite/build.sh $TMPDIR/php
    '';
    installPhase = "install -D -m 0755 $TMPDIR/php/bin/php-test $out/bin/php-test";
  };

  # OCaml 5.5.2, the tarball tools/nonos_ocaml/pins.py pins and checks, from
  # the places pins.py tries in turn.
  ocamlTarball = pkgs.fetchurl {
    urls = [ "https://caml.inria.fr/pub/distrib/ocaml-5.5/ocaml-5.5.2.tar.gz"
      "https://deb.debian.org/debian/pool/main/o/ocaml/ocaml_5.5.2.orig.tar.gz" ];
    sha256 = "0b2fa96469edb7dd770afba8bcab72808ebb308fe5d3b9379f42d7956523fa86";
  };

  # Chosen tests of the OCaml testsuite compiled ahead for the NONOS C
  # library (userland/capsule_ocaml_test): the C library, then the OCaml of
  # the build machine and the cross compiler (build.sh keeps them only once
  # nonos-native-check holds every object of the target and the programs),
  # then ocaml-test made with it.
  ocamlTest = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-ocaml-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_ocaml" "userland/nonos_ruby/suite/unpack.h"
      "userland/nonos_perl/suite/place.h" "tools/nonos_ocaml" "tools/nonos_ruby" "tools/nonos_rust_musl"
      "tools/nonos-native-check" "tools/nonos_native_check" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
      mkdir -p $TMPDIR/dl && ln -s ${ocamlTarball} $TMPDIR/dl/ocaml-5.5.2.tar.gz
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl NONOS_OCAML_HOST=$TMPDIR/ocaml-host \
        JOBS=$NIX_BUILD_CORES bash userland/nonos_ocaml/build.sh $TMPDIR/ocaml
      NONOS_SRC_CACHE=$TMPDIR/dl NONOS_MUSL=$TMPDIR/musl bash userland/nonos_ocaml/suite/build.sh $TMPDIR/ocaml
    '';
    installPhase = "install -D -m 0755 $TMPDIR/ocaml/bin/ocaml-test $out/bin/ocaml-test";
  };

  # erlang-test and elixir-test, both on the BEAM of userland/nonos_erlang.
  beamTest = import ./beam-test.nix { inherit pkgs lib pins src linuxBuiltins; };
  # The SQLite amalgamation cc-test compiles, the zip tools/nonos_llvm/pins.py
  # pins and checks.
  sqliteAmalgamation = pkgs.fetchurl {
    url = "https://www.sqlite.org/2025/sqlite-amalgamation-3500400.zip";
    sha256 = "1d3049dd0f830a025a53105fc79fd2ab9431aea99e137809d064d8ee8356b032";
  };
  # The source tree of the same release and Tcl 8.6.16, for the test suite
  # of SQLite in testfixture (userland/nonos_llvm/sqlite/build.sh); zlib is
  # the tarball of PHP above, the same bytes.
  sqliteSrcZip = pkgs.fetchurl {
    url = "https://www.sqlite.org/2025/sqlite-src-3500400.zip";
    sha256 = "b7b4dc060f36053902fb65b344bbbed592e64b2291a26ac06fe77eec097850e9";
  };
  tclTarball = pkgs.fetchurl {
    url = "https://downloads.sourceforge.net/project/tcl/Tcl/8.6.16/tcl8.6.16-src.tar.gz";
    sha256 = "91cb8fa61771c63c262efb553059b7c7ad6757afa5857af6265e4b0bdc2a14a5";
  };

  # clang and ld.lld on NONOS (userland/nonos_llvm/toolchain.sh): the C
  # library and libc++ on it, built into the output so their drivers name
  # it, then the table generators for the build machine (with the cc of
  # stdenv) and the cross build of clang and lld, every archive and program
  # held to nonos-native-check. The output keeps what cc-test links against.
  # Only the C library, libc++, the LLVM recipe and the tools that build
  # them reach it, so cc-test and its tests rebuild without it.
  ccToolchain = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-cc-toolchain";
    src = src.paths [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl/build.sh" "userland/nonos_musl/dev_probe.sh"
      "userland/nonos_musl/fetch.sh" "userland/nonos_musl/nonos-cc.in" "userland/nonos_musl/remove.list"
      "userland/nonos_musl/overlay" "userland/nonos_musl/strptime.patch" "userland/nonos_musl/thread-name.patch"
      "userland/nonos_musl/arc4random.patch" "userland/nonos_libcxx/build.sh" "userland/nonos_libcxx/nonos-c++.in"
      "userland/nonos_llvm/toolchain.sh" "userland/nonos_llvm/source.sh" "userland/nonos_llvm/host.sh"
      "userland/nonos_llvm/cross.sh" "userland/nonos_llvm/carry.sh" "userland/nonos_llvm/x86_64-nonos-user.cfg"
      "userland/nonos_llvm/patches" "tools/nonos_llvm/__init__.py" "tools/nonos_llvm/__main__.py"
      "tools/nonos_llvm/pins.py" "tools/nonos_llvm/source.py" "tools/nonos_llvm/size.py" "tools/nonos_llvm/span.py"
      "tools/nonos_llvm/sqlite_args.py" "tools/nonos_rust_musl/__init__.py" "tools/nonos_rust_musl/elf_interp.py"
      "tools/nonos_rust_musl/tree.py" "tools/nonos-native-check" "tools/nonos_native_check" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils pins.cmake
      pkgs.ninja pkgs.gnumake pkgs.gnupatch pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $out/musl
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
      mkdir -p $TMPDIR/dl
      ln -s ${llvmProjectTarball} $TMPDIR/dl/llvm-project-21.1.8.src.tar.xz
      LLVM_DL=$TMPDIR/dl NONOS_SYSROOT=$out/musl/sysroot bash userland/nonos_libcxx/build.sh $out/cxx x86_64
      HOST_CC=cc HOST_CXX=c++ NONOS_MUSL=$out/musl NONOS_LIBCXX=$out/cxx NONOS_SRC_CACHE=$TMPDIR/dl \
        NONOS_LLVM_TOOLCHAIN=$out JOBS=$NIX_BUILD_CORES bash userland/nonos_llvm/toolchain.sh $TMPDIR/llvm
    '';
    # The sources and objects of the C library and libc++ are not read past
    # their build: the drivers, the sysroots and the probe object stay.
    installPhase = "rm -rf $out/musl/src $out/cxx/src $out/cxx/build";
  };

  # cc-test (userland/capsule_cc_test), built against the toolchain above
  # by userland/nonos_llvm/build.sh: the configuration of the cross build
  # with cc-test, the SQLite suite and the pack, then the objects of cc/
  # and the link, the program held to nonos-native-check. It reads only
  # the files of that build and the tool modules it imports.
  ccTest = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-cc-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_llvm/build.sh" "userland/nonos_llvm/source.sh"
      "userland/nonos_llvm/cross.sh" "userland/nonos_llvm/patches" "userland/nonos_llvm/cc"
      "userland/nonos_llvm/test" "userland/nonos_llvm/sqlite" "userland/nonos_ruby/suite/unpack.h"
      "tools/nonos_llvm/__init__.py" "tools/nonos_llvm/__main__.py" "tools/nonos_llvm/pack.py"
      "tools/nonos_llvm/pins.py" "tools/nonos_llvm/source.py" "tools/nonos_llvm/size.py" "tools/nonos_llvm/span.py"
      "tools/nonos_llvm/sqlite_args.py" "tools/nonos_ruby/__init__.py" "tools/nonos_ruby/carry.py"
      "tools/nonos_ruby/pack.py" "tools/nonos_rust_musl/__init__.py" "tools/nonos_rust_musl/elf_interp.py"
      "tools/nonos_rust_musl/tree.py" "tools/nonos_rustc/__init__.py" "tools/nonos_rustc/pins.py"
      "tools/nonos_rustc/procmacro.py" "tools/nonos_rustc/prune.py" "tools/nonos-native-check"
      "tools/nonos_native_check" "src/syscall/microkernel/capsule_load/bounds.rs"
      "userland/capsule_vfs/src/store/fdtable/types.rs" ];
    nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils pins.cmake
      pkgs.ninja pkgs.gnumake pkgs.gnupatch pins.python pkgs.unzip ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
      mkdir -p $TMPDIR/dl
      ln -s ${llvmProjectTarball} $TMPDIR/dl/llvm-project-21.1.8.src.tar.xz
      ln -s ${sqliteAmalgamation} $TMPDIR/dl/sqlite-amalgamation-3500400.zip
      ln -s ${sqliteSrcZip} $TMPDIR/dl/sqlite-src-3500400.zip
      ln -s ${tclTarball} $TMPDIR/dl/tcl8.6.16-src.tar.gz
      ln -s ${phpZlibTarball} $TMPDIR/dl/zlib-1.3.1.tar.gz
      HOST_CC=cc HOST_CXX=c++ NONOS_MUSL=${ccToolchain}/musl NONOS_LIBCXX=${ccToolchain}/cxx \
        NONOS_LLVM_TOOLCHAIN=${ccToolchain} NONOS_SRC_CACHE=$TMPDIR/dl JOBS=$NIX_BUILD_CORES \
        bash userland/nonos_llvm/build.sh $TMPDIR/llvm
    '';
    installPhase = "install -D -m 0755 $TMPDIR/llvm/bin/cc-test $out/bin/cc-test";
  };

  # The Rust source of the nightly rust-toolchain.toml pins, and the ripgrep
  # crate of sources.txt, both pinned and checked in tools/nonos_rustc/pins.py.
  rustcSrcTarball = pkgs.fetchurl {
    url = "https://static.rust-lang.org/dist/2026-01-16/rustc-nightly-src.tar.xz";
    sha256 = "f64183caba1331db5513f2134cc4707025ab25e3efe6594b246c462ec31081ca";
  };
  ripgrep15Crate = pkgs.fetchurl {
    url = "https://static.crates.io/crates/ripgrep/ripgrep-15.2.0.crate";
    sha256 = "a30750b6d0743bfdd2656ebbaf4555aa278c43144b84bc389bcbfa399485ec71";
  };
  # The crates of ripgrep vendored from its kept lock by the cargo of the
  # pinned nightly: a fixed output, the tarball of tools/nonos_rustc/vendor.py,
  # whose sha256 is VENDOR_SHA256 there; the build of rustc-test reads it and
  # fetches nothing.
  ripgrepVendor = pkgs.stdenvNoCC.mkDerivation {
    name = "ripgrep-15.2.0-vendor.tar.gz";
    src = src.paths [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "tools/nonos_rustc" "tools/nonos_llvm" "tools/nonos_rust_musl"
      "tools/nix/locks/ripgrep-15.2.0.Cargo.lock" ];
    nativeBuildInputs = [ pins.rust pins.python ];
    outputHashMode = "flat";
    outputHashAlgo = "sha256";
    outputHash = "a33ea815c3f06aab7b3cc441c4145d9a3f480b242a0592eb8fe956d34f8dcd5f";
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR SSL_CERT_FILE=${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt
      mkdir -p $TMPDIR/dl && ln -s ${ripgrep15Crate} $TMPDIR/dl/ripgrep-15.2.0.crate
      root=$PWD
      crate="$(cd tools && python3 -m nonos_rustc crate $TMPDIR/dl $TMPDIR/rg $root)"
      (cd tools && python3 -m nonos_rustc vendor "$crate" $TMPDIR/vendor.tar.gz)
    '';
    installPhase = "install -m 0644 $TMPDIR/vendor.tar.gz $out";
  };

  # rustc and cargo on NONOS and rustc-test (userland/capsule_rustc_test): the
  # C library, libc++ on it, then userland/nonos_rustc/build.sh, whose Rust
  # bootstrap takes the pinned nightly as its stage 0 (the commit of the
  # source), builds LLVM of the source and rustc, cargo and rust-lld for the
  # musl triple on the NONOS C library, and holds each program to
  # nonos-native-check. perl runs the configure of the OpenSSL cargo vendors.
  rustcTest = pkgs.stdenv.mkDerivation {
    name = "nonos-upstream-rustc-test";
    src = src.recipe [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_libcxx" "userland/nonos_rustc"
      "userland/x86_64-nonos-user.json" "toolchain/nonos-std" "toolchain/nonos-rt" "rust-toolchain.toml"
      "tools/nonos_rustc" "tools/nonos_llvm" "tools/nonos_ruby" "tools/nonos_rust_musl" "tools/nonos-native-check"
      "tools/nonos_native_check" "tools/nix/locks/ripgrep-15.2.0.Cargo.lock"
      "src/syscall/microkernel/capsule_load/bounds.rs" "src/elf/loader/core/image_pages.rs" "src/security/boot/slots/read.rs" "userland/capsule_vfs/src/store/fdtable/types.rs" ];
    nativeBuildInputs = [ pins.rust pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.binutils
      pins.cmake pkgs.ninja pkgs.gnumake pkgs.gnupatch pkgs.perl pins.python ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR
      MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
      export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
      mkdir -p $TMPDIR/dl
      ln -s ${llvmProjectTarball} $TMPDIR/dl/llvm-project-21.1.8.src.tar.xz
      ln -s ${rustcSrcTarball} $TMPDIR/dl/rustc-nightly-src.tar.xz
      ln -s ${ripgrep15Crate} $TMPDIR/dl/ripgrep-15.2.0.crate
      ln -s ${ripgrepVendor} $TMPDIR/dl/ripgrep-15.2.0-vendor.tar.gz
      LLVM_DL=$TMPDIR/dl NONOS_SYSROOT=$TMPDIR/musl/sysroot bash userland/nonos_libcxx/build.sh $TMPDIR/cxx x86_64
      NONOS_RUST_STAGE0=${pins.rust} NONOS_MUSL=$TMPDIR/musl NONOS_LIBCXX=$TMPDIR/cxx NONOS_SRC_CACHE=$TMPDIR/dl \
        JOBS=$NIX_BUILD_CORES bash userland/nonos_rustc/build.sh $TMPDIR/rust
    '';
    installPhase = "install -D -m 0755 $TMPDIR/rust/bin/rustc-test $out/bin/rustc-test";
  };

  upstream = {
    libc-test = libcTest;
    libcxx-test = libcxxTest;
    zig-test = zigTest;
    zig-std = zigStd;
    lua-test = luaTest;
    ruby-test = rubyTest;
    perl-test = perlTest;
    php-test = phpTest;
    ocaml-test = ocamlTest;
    # haskell-test, GHC programs, and r-test, R, both of the NONOS C library.
    haskell-test = import ./haskell-test.nix { inherit pkgs pins src linuxBuiltins; };
    r-test = import ./r-test.nix { inherit pkgs lib pins src linuxBuiltins llvmProjectTarball; };
    # swift-embedded-test, Embedded Swift, and dart-hello, Dart compiled
    # ahead, both of the NONOS C library.
    swift-embedded-test = import ./swift-embedded-test.nix { inherit pkgs lib pins src linuxBuiltins; };
    dart-hello = import ./dart-runtime.nix { inherit pkgs lib pins src linuxBuiltins llvmProjectTarball; };
    java-test = import ./java-test.nix { inherit pkgs pins src linuxBuiltins llvmProjectTarball phpZlibTarball; };
    inherit (beamTest) erlang-test elixir-test;
    cc-test = ccTest;
    rustc-test = rustcTest;
    go-std = goStd;
    go-test = import ./go-test.nix { inherit pkgs pins src goNonos; };
    # wasm, the WebAssembly runtime, a development tool capsule.
    wasm = import ./wasm.nix { inherit pkgs pins src linuxBuiltins; };
    # test262, QuickJS-ng run-test262, a development tool capsule; the suite
    # rides a packages drive (userland/nonos_js/test262/drive.sh).
    test262 = pkgs.stdenv.mkDerivation {
      name = "nonos-upstream-test262";
      dontFixup = true;
      src = src.paths [ "tools/nonos-source-fetch" "tools/nonos_source_fetch" "userland/nonos_musl" "userland/nonos_js/test262" "tools/nonos-native-check" "tools/nonos_native_check" "tools/nonos_test262"
        "tools/nonos_libc_compare" ];
      nativeBuildInputs = [ pins.llvm.clang-unwrapped pins.llvm.llvm pins.llvm.lld pkgs.gnumake pkgs.perl pkgs.gnupatch pkgs.unzip pins.python ];
      dontConfigure = true;
      buildPhase = ''
        export HOME=$TMPDIR
        MUSL_CC=clang MUSL_TARBALL=${pkgs.musl.src} bash userland/nonos_musl/build.sh $TMPDIR/musl
        export NONOS_RT=${linuxBuiltins}/lib/libclang_rt.builtins-x86_64.a
        mkdir -p $TMPDIR/dl && cp -rL ${test262Src}/* $TMPDIR/dl/
        QJS_DIR=$TMPDIR/dl TEST262_DRIVE=0 CC=$TMPDIR/musl/nonos-cc bash userland/nonos_js/test262/build.sh $TMPDIR/t262
      '';
      installPhase = "install -D -m 0755 $TMPDIR/t262/bin/run-test262 $out/bin/test262";
    };
    cpython = cpython;
    rg = upstreamTool { tool = "rg"; dir = "userland/upstream-src/ripgrep-14.1.1"; lock = ./locks/ripgrep-14.1.1.Cargo.lock; };
    sd = upstreamTool { tool = "sd"; dir = "userland/upstream-src/sd-1.0.0"; lock = src.root + "/userland/upstream-src/sd-1.0.0/Cargo.lock"; };
    tokio-smoke = upstreamTool { tool = "tokio-smoke"; dir = "userland/upstream-src/tokio-smoke"; lock = src.root + "/userland/upstream-src/tokio-smoke/Cargo.lock"; };
    # The test runner of the Go standard library, a development capsule.
    go-tests = pkgs.stdenvNoCC.mkDerivation {
      name = "nonos-upstream-go-tests";
      src = src.paths [ "userland/capsule_go_tests/src" ];
      dontConfigure = true;
      buildPhase = ''
        export HOME=$TMPDIR GOCACHE=$TMPDIR/cache GOOS=nonos GOARCH=amd64 CGO_ENABLED=0 GOTOOLCHAIN=local GOFLAGS=
        cd userland/capsule_go_tests/src
        ${goNonos}/bin/go build -trimpath -buildvcs=false -o $TMPDIR/go_tests .
      '';
      installPhase = ''
        install -D -m 0755 $TMPDIR/go_tests $out/bin/go_tests
      '';
      dontFixup = true;
    };
    # The Go port bring-up proof, a development capsule, built by goNonos.
    go-proof = pkgs.stdenvNoCC.mkDerivation {
      name = "nonos-upstream-go-proof";
      src = src.paths [ "userland/capsule_go_proof/src" "userland/capsule_go_proof/build.sh" "userland/nonos_go/test" "tools/nonos-native-check" "tools/nonos_native_check" ];
      nativeBuildInputs = [ pkgs.gawk pins.llvm.llvm ];
      dontConfigure = true;
      buildPhase = ''
        export HOME=$TMPDIR GOCACHE=$TMPDIR/cache
        bash userland/capsule_go_proof/build.sh ${goNonos}/bin/go $TMPDIR/go_proof x86_64
      '';
      installPhase = ''
        install -D -m 0755 $TMPDIR/go_proof $out/bin/go_proof
      '';
      dontFixup = true;
    };
  } // lib.genAttrs rdrandTools (t: upstreamTool {
    tool = t;
    dir = "userland/upstream-src/${t}";
    lock = src.root + "/userland/upstream-src/${t}/Cargo.lock";
    features = toolFeatures.${t} or "--no-default-features";
    rdrand = true;
  });

  # A prebuilt capsule names the file make would copy; this maps that file to
  # the derivation that makes it.
  prebuiltFrom =
    e:
    let
      p = e.prebuilt;
      m = builtins.match "target/upstream-([^/]+)/.*" p;
      l = builtins.match "target/linux-userland/(.*)" p;
    in
    if m != null then "${upstream.${builtins.head m}}/bin/${baseNameOf p}"
    else if l != null then "${linuxUserland}/${builtins.head l}"
    else throw "capsule ${e.slug}: no derivation makes ${p}";

  prebuilt =
    e:
    pkgs.runCommand "nonos-capsule-${e.slug}" { } ''
      mkdir -p $out
      cp ${prebuiltFrom e} $out/${e.bin}
      ${lib.optionalString (e.slug == "cpython") ''
        cp -r ${upstream.cpython}/lib $out/lib
        cp ${upstream.cpython}/pip.conf $out/pip.conf
      ''}
      ${lib.optionalString (e.slug == "wasm") "install -D -m 0644 ${wasmSpecBundle} $out/share/wasm-spec/core.bundle"}
      ${lib.optionalString (e.slug == "java-test") "install -D -m 0644 ${upstream.java-test}/share/java-test.pack $out/share/java-test.pack"}
      ${lib.optionalString (e.slug == "r-test") "install -D -m 0644 ${upstream.r-test}/share/r-test.pack $out/share/r-test.pack"}
    '';

  one = e: if e.prebuilt != "" then prebuilt e else compiled e;
  bySlug = lib.listToAttrs (map (e: lib.nameValuePair e.slug (one e)) catalogue);

  # The development capsule set: bySlug, but each capsule that declares
  # CAPSULE_DEV_CARGO_FEATURES built again with them, as
  # nonos-capsule-<slug>-dev, the name the seal refuses for a release. Only an
  # image that is not a release takes this set (image.nix, artifacts.nix, the
  # seal). The features come from capsules-dev.json, which only this reads, so
  # no release derivation sees them.
  devFeatures = lib.listToAttrs (map (r: lib.nameValuePair r.slug r.dev_cargo_features) (lib.importJSON ./capsules-dev.json));
  devOf =
    e:
    assert lib.assertMsg (e.prebuilt == "") "capsule ${e.slug}: a prebuilt capsule cannot take CAPSULE_DEV_CARGO_FEATURES";
    e // {
      cargo_features = lib.concatStringsSep "," (builtins.filter (f: f != "") [ e.cargo_features devFeatures.${e.slug} ]);
      suffix = "-dev";
    };
  # A row with dev optional caps alone (CAPSULE_DEV_OPTIONAL_CAPS) changes the
  # the manifest of the seal, not the build: only rows with features are built again.
  withDev = builtins.filter (e: (devFeatures.${e.slug} or "") != "") catalogue;
in
{
  inherit catalogue rustStd mkRustStd rt sysroot upstream bySlug goNonos goStdTests goStdSet withDev;
  # The sources these builds fetch by a pin of their own rather than
  # tools/nix/sources.txt, for the bill of materials (sbom.nix).
  pinnedSources = lib.mapAttrs' (v: p: lib.nameValuePair cpythonSources.${v} p) cpythonPins // {
    ripgrep-crate = { inherit (ripgrepPin) url; hash = ripgrepPin.sha256; };
    libc-test = { url = "git+${libcTestPin.url}@${libcTestPin.rev}"; inherit (libcTestPin) hash; };
  };
  bySlugDev = bySlug // lib.listToAttrs (map (e: lib.nameValuePair e.slug (compiled (devOf e))) withDev);
}
