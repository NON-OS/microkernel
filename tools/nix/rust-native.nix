# The Rust toolchain `nonos dev build` runs on the machine (A2.2,
# docs/architecture/developer-builds.md): the pinned nightly rustc and cargo as
# Rust publishes them for a musl Linux host, which the Linux personality
# runs, with the NONOS target std sysroot (capsules.sysroot) merged in.
# rustc reads a sysroot only from the build of itself that made it, so the
# date here is rust-toolchain.toml nightly and the sysroot is built by
# that same nightly.
{ pkgs, sysroot }:
let
  date = "2026-01-16";
  host = "x86_64-unknown-linux-musl";
  # Each component as the channel manifest for that date names it
  # (dist/<date>/channel-rust-nightly.toml, xz_hash).
  component = name: sha256: pkgs.fetchurl {
    url = "https://static.rust-lang.org/dist/${date}/${name}-nightly-${host}.tar.xz";
    inherit sha256;
  };
  rustc = component "rustc" "fa072494b173f188710daaa2fd8510c421bd3826a22a53e134068bc1e3fca44c";
  cargo = component "cargo" "4675f54204857735589a1709915aea7539a2d6a824dd0c159c3bffe692d1fee8";
  # The std of the host, which build scripts and procedural macros link.
  hostStd = component "rust-std" "fa4613b00ee406dd2bcd25f1cb70491f092abcb18cfa3a3214884659483104a6";
in
pkgs.runCommand "nonos-rust-native" { nativeBuildInputs = [ pkgs.xz ]; } ''
  for c in ${rustc} ${cargo} ${hostStd}; do
    rm -rf $TMPDIR/c && mkdir -p $TMPDIR/c
    tar -xJf $c -C $TMPDIR/c --strip-components=1
    bash $TMPDIR/c/install.sh --prefix=$out --disable-ldconfig --without=rust-docs >/dev/null
  done
  # librustc_driver and rust-lld unwind through libgcc_s, which Rust musl
  # build expects the host to have; the machine of the personality has none, so a
  # musl-built one goes where each its $ORIGIN/../lib path looks.
  for d in $out/lib $out/lib/rustlib/${host}/lib; do
    mkdir -p $d
    cp ${pkgs.pkgsMusl.stdenv.cc.cc.lib}/lib/libgcc_s.so.1 $d/
  done
  cp -r ${sysroot}/lib/rustlib/x86_64-nonos-user $out/lib/rustlib/
  chmod -R u+w $out/lib/rustlib/x86_64-nonos-user
  # What the install wrote that the machine has no use for.
  rm -rf $out/share/doc $out/lib/rustlib/uninstall.sh $out/lib/rustlib/install.log
  test -x $out/bin/rustc && test -x $out/bin/cargo && test -f $out/lib/libgcc_s.so.1 && test -f $out/lib/rustlib/${host}/lib/libgcc_s.so.1
  test -x $out/lib/rustlib/${host}/bin/rust-lld
  test -n "$(ls $out/lib/rustlib/x86_64-nonos-user/lib/libstd-*.rlib)"
''
