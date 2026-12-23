# go-std (userland/capsule_go_std): batch K of the Go standard library tests
# built into one program by the toolchain of the port. build.sh keeps it
# only once nonos-native-check holds it to the trap entries of the port and
# it is at most 16 MiB. spec is [store] go_std of nonos.toml (3, "5-10" or
# [5, 6]); its first batch is the kernel tool go-std, and the seal builds
# each further one as go-std-batch-K (tools/nonos_seal/go_std.py), after it
# checks the whole setting (tools/nonos_go_std/spec.py).
{ pkgs, lib, pins, src, goNonos, spec }:
rec {
  first =
    if builtins.isInt spec then spec
    else if builtins.isList spec then builtins.head (builtins.sort builtins.lessThan spec)
    else lib.toInt (lib.trim (builtins.head (lib.splitString "-" spec)));
  # One batch a paragraph of batches.txt.
  batches = lib.range 1 (builtins.length (builtins.filter (p: builtins.match "[[:space:]]*" p == null)
    (lib.splitString "\n\n" (builtins.readFile (src.root + "/userland/nonos_go/std/batches.txt")))));
  mk = batch: pkgs.stdenvNoCC.mkDerivation {
    name = "nonos-upstream-go-std-${toString batch}";
    src = src.paths [ "userland/nonos_go/std" "userland/nonos_go/test/traps-x86_64.txt" "tools/nonos_go_std"
      "tools/nonos-native-check" "tools/nonos_native_check" ];
    nativeBuildInputs = [ pins.python pkgs.gawk pins.llvm.llvm ];
    dontConfigure = true;
    dontFixup = true;
    buildPhase = ''
      export HOME=$TMPDIR GOCACHE=$TMPDIR/cache
      mkdir -p $TMPDIR/nonos_go && ln -s ${goNonos} $TMPDIR/nonos_go/go
      bash userland/nonos_go/std/build.sh $TMPDIR/nonos_go $TMPDIR/go-std ${toString batch} x86_64
    '';
    installPhase = "install -D -m 0755 $TMPDIR/go-std/go-std $out/bin/go-std";
  };
  outputs = lib.listToAttrs (map (k: lib.nameValuePair "go-std-batch-${toString k}" (mk k)) batches);
}
