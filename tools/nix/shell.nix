# `nix develop`: the exact toolchain the flake builds with, plus what booting,
# sealing and checking need. Nothing here comes from the host, so a shell on
# Arch, Debian, macOS or WSL2 is the same shell.
{ pkgs, lib, pins, userland, capsules }:
let
  # Secure Boot signing and the TPM command-line tools exist only for Linux;
  # on macOS the seal signs with osslsigncode and the TPM proofs run in CI.
  # musl-gcc builds the Linux guests' C programs (userland/linux_guests/Guests.mk);
  # the Linux lane of the selftest failed in this shell without it. Only the command
  # is put on PATH: musl as a shell package put its lib and include on every
  # host link (NIX_LDFLAGS), and the build scripts' links then found no open64.
  # It drives the unwrapped gcc, whose own lib holds the libatomic its specs
  # name, and a dynamic program asks for the loader of musl where a guest has it,
  # /lib, as Debian and Alpine musl-gcc do, not in the Nix store.
  muslGcc = pkgs.writeShellScriptBin "musl-gcc" ''
    REALGCC=${pkgs.stdenv.cc.cc}/bin/gcc exec ${pkgs.musl.dev}/bin/musl-gcc "$@" \
      -L${pkgs.stdenv.cc.cc}/lib -Wl,--dynamic-linker=/lib/ld-musl-x86_64.so.1
  '';
  linuxOnly = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.sbsigntool pkgs.tpm2-tools muslGcc ];
  # QEMU build of the UEFI firmware, the same on every host.
  firmware = "${pkgs.qemu}/share/qemu";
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
    pins.pythonTools
    pins.llvm.clang-unwrapped
    pins.llvm.llvm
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
  # musl libc.so, also its loader, which the Linux guests embed (Guests.mk).
  MUSL_LIBC = lib.optionalString pkgs.stdenv.hostPlatform.isLinux "${pkgs.musl}/lib/libc.so";
  OVMF = "${firmware}/edk2-x86_64-code.fd";
  OVMF_VARS = "${firmware}/edk2-i386-vars.fd";
  AAVMF = "${firmware}/edk2-aarch64-code.fd";
  AAVMF_VARS = "${firmware}/edk2-arm-vars.fd";

  shellHook = ''
    echo "NONOS: nix build to build, nix flake check to check (tools/nix/README.md)." >&2
  '';
}
