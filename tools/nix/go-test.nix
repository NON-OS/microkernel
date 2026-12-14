# The upstream build of go-test (userland/capsule_go_test), which
# capsules.nix imports: the go tool, compile, asm and link for nonos/amd64
# and nonos/arm64, built by userland/nonos_go/build-tools.sh with the
# toolchain of the port, each kept only once tools/nonos_go_probe/check.py
# holds it to the trap entries of the port. bin/go-test is the go tool of
# nonos/amd64; pack/ holds the compile, asm and link images the kernel
# carries for it by name (src/security/local_build/named_go.rs).
{ pkgs, pins, src, goNonos }:
pkgs.stdenvNoCC.mkDerivation {
  name = "nonos-upstream-go-test";
  src = src.paths [ "userland/nonos_go/build-tools.sh" "tools/nonos_go_probe" ];
  nativeBuildInputs = [ pins.python ];
  dontConfigure = true;
  dontFixup = true;
  buildPhase = ''
    export HOME=$TMPDIR
    mkdir -p $TMPDIR/nonos_go && ln -s ${goNonos} $TMPDIR/nonos_go/go
    bash userland/nonos_go/build-tools.sh $TMPDIR/nonos_go $TMPDIR/tools
  '';
  installPhase = ''
    install -D -m 0755 $TMPDIR/tools/nonos_amd64/go/bin/go.elf $out/bin/go-test
    for t in compile asm link; do
      install -D -m 0644 $TMPDIR/tools/nonos_amd64/go/pkg/tool/nonos_amd64/$t.elf $out/pack/$t.elf
    done
  '';
}
