# `nix develop`: the exact toolchain the flake builds with, plus what booting,
# sealing and checking need. Nothing here comes from the host, so a shell on
# Arch, Debian, macOS or WSL2 is the same shell.
{ pkgs, lib, pins, userland, capsules }:
let
  # Secure Boot signing and the TPM command-line tools exist only for Linux;
  # on macOS the seal signs with osslsigncode and the TPM proofs run in CI.
  linuxOnly = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.sbsigntool pkgs.tpm2-tools ];
  # QEMU build of the UEFI firmware, the same on every host.
  firmware = "${pkgs.qemu}/share/qemu";
  # The x86 guest needs x86_64 Linux musl even when the shell runs on ARM.
  x86Musl = if pkgs.stdenv.hostPlatform.isLinux && pkgs.stdenv.hostPlatform.isx86_64
    then pkgs.musl
    else pkgs.pkgsCross.musl64.musl;
  # Every tool, as the packages themselves. The apps put these on PATH
  # (tools/nix/apps.nix): read back off the shell, the list of mkShell holds each
  # the dev output of the package, whose bin has no xorriso, openssl or jq.
  tools = [
    # The pinned nightly with rust-src, the UEFI and wasm32 targets, and the
    # std platform layer already applied to a copy of it, so make never has
    # to patch a sysroot or add a target.
    (capsules.mkRustStd pins.rustShell)
    userland.zig
    pins.cmake
    # The generator userland/nonos_libcxx/build.sh hands cmake.
    pkgs.ninja
    pins.pythonTools
    pins.llvm.clang-unwrapped
    pins.llvm.llvm
    # The linker clang names with -fuse-ld=lld, as the libc-test and CPython
    # capsules' C builds do; clang alone ships without it.
    pins.llvm.lld
    # boot, measure and inspect
    pkgs.qemu
    pins.swtpm
    pkgs.gnutls
    # image assembly and signing
    pkgs.xorriso
    pkgs.mtools
    pkgs.gptfdisk
    pkgs.dosfstools
    pkgs.osslsigncode
    pkgs.openssl
    # How openssl-sys finds the OpenSSL above when a crate that links it is
    # built in this shell (nonos-harden). Without it the crate fell back to
    # the host /usr/include, a different OpenSSL from the library it links.
    pkgs.pkg-config
    pkgs.b3sum
    # the verify page smoke test and the browser prelude tests
    pkgs.nodejs
    # the supply chain lane: advisories, licences, the cargo SBOM
    pkgs.cargo-audit
    pkgs.cargo-deny
    pkgs.cargo-cyclonedx
    # the make surface and the scripts it runs
    pkgs.gnumake
    pkgs.git
    pkgs.jq
    pkgs.perl
    pkgs.coreutils
    pkgs.findutils
    # the Linux userland build scripts the make lane runs in this shell: unzip
    # reads the module zips of gojq, go builds gojq, the mrbc of ruby builds mruby.
    pkgs.unzip
    pins.go
    pkgs.ruby
    # what the configure of OpenJDK asks for beyond the above
    # (userland/nonos_java/README.md): autoconf makes its configure, zip packs
    # the archives of the build.
    pkgs.autoconf
    pkgs.zip
    # the Fortran compiler of R (userland/nonos_r), named by NONOS_FLANG below
    pins.llvm.flang-unwrapped
  ] ++ linuxOnly;
in
pkgs.mkShell {
  name = "nonos";
  packages = tools;
  passthru.tools = tools;

  # The make lanes run only here (the Makefile enters this shell), and read
  # these instead of searching the host.
  NONOS_IN_FLAKE = "1";
  NONOS_PYTHON = "python3";
  NONOS_ZIG = "${userland.zig}/zig";
  NONOS_CMAKE = "${pins.cmake}/bin/cmake";
  NONOS_STD_PATCHED = "1";
  NONOS_TIMEZONE_DATA = pins.zoneinfo.directory;
  # The compiler-rt builtins tools/nonos_builtins/test_half.py builds and probes.
  NONOS_COMPILER_RT_BUILTINS = "${pins.llvm.compiler-rt.src}/compiler-rt/lib/builtins";
  # The Linux guests the linux lane boots of the selftest (userland/linux_guests/
  # Guests.mk): built against musl by zig, as nixpkgs' musl-gcc wrapper does
  # not link with the gcc of this shell; and the libc.so of musl, also its loader,
  # which the ldmusl guest serves as /lib/ld-musl-x86_64.so.1.
  NONOS_LINUX_MUSL_CC = "${userland.zig}/zig cc -target x86_64-linux-musl";
  NONOS_LINUX_MUSL_LIBC = "${x86Musl}/lib/libc.so";
  # The same for the guests of an aarch64 image (Guests.mk, NONOS_USER_TARGET).
  NONOS_LINUX_MUSL_LIBC_AARCH64 = "${pkgs.pkgsCross.aarch64-multiplatform-musl.musl}/lib/libc.so";
  # R (userland/nonos_r/flang.sh): the flang of flake.lock, unwrapped, and
  # the source of its flang-rt, never a flang found on PATH; the flang-rt of
  # the build machine links the host R of the Linux reference (suite/host.sh).
  NONOS_FLANG = "${pins.llvm.flang-unwrapped}/bin/flang";
  NONOS_FLANG_RT_SRC = "${pins.llvm.flang-rt.src}";
  NONOS_FLANG_RT_HOST = "${pins.llvm.flang-rt}/lib/clang/${lib.versions.major pins.llvm.flang-rt.version}/lib/x86_64-unknown-linux-gnu";
  # Embedded Swift (userland/nonos_swift/swift.sh): the swift-frontend of
  # flake.lock, never one found on PATH, the lib/swift of its embedded
  # standard library and the Swift source of the same release, whose
  # test/embedded swift-embedded-test carries.
  NONOS_SWIFT_FRONTEND = "${pins.swift.swiftc}/bin/swift-frontend";
  NONOS_SWIFT_RESOURCE = "${pins.swift.stdlib.dev}/lib/swift";
  NONOS_SWIFT_SRC = "${pins.swift.swiftc.src}";
  # The Go guests' toolchain, as a path: Guests.mk names it as a prerequisite.
  NONOS_GO = "${pins.go}/bin/go";
  OVMF = "${firmware}/edk2-x86_64-code.fd";
  OVMF_VARS = "${firmware}/edk2-i386-vars.fd";
  AAVMF = "${firmware}/edk2-aarch64-code.fd";
  AAVMF_VARS = "${firmware}/edk2-arm-vars.fd";

  shellHook = ''
    echo "NONOS: nix build to build, nix flake check to check (tools/nix/README.md)." >&2
  '';
}
