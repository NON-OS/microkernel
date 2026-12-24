# The dev-scope check (adr/0007-dev-set-scoped-tests.md). What the flake
# evaluates of the carried development set, written to one JSON file and held
# by scripts/check_dev_scope.py to the groups tools/nonos_preflight chooses:
# the carried list of every output that is not a release, each again with
# [store] std_tests, [store] wasm_spec, spawn-proof and java-test; the release
# outputs, which carry no set; the release kernel guard of image.nix, on
# standard and on standard with each dev_only feature no assert of config.nix
# covers; and the derivation closure of selftest-dev and of its carried set,
# walked in the derivation files themselves, so nothing they build is built:
# their paths go in with no output dependency, and the closure of an input
# source is in the sandbox (exportReferencesGraph would add every output).
{ pkgs, lib, pins, src, capsules, config, image, artifacts }:
let
  resolve = p: dev: config.resolve (config.file // { profile = p; } // lib.optionalAttrs dev { dev = true; });
  all = lib.concatMap (p: [ (resolve p false) (resolve p true) ]) (builtins.attrNames config.profiles);
  dev = builtins.filter (c: !c.release) all;
  case = c: list: { inherit (c) name release store enabled; inherit list; };
  devOnly = c: map (e: e.slug) (builtins.filter (e: e.dev_only) (image.devCarried c));
  synthetic = lib.concatMap (c: map (more: let x = c // more; in case x (devOnly x)) [
    { store = c.store // { std_tests = true; }; }
    { store = c.store // { wasm_spec = true; }; }
    { enabled = c.enabled ++ [ "nonos-capsule-spawn-proof" ]; }
    { enabled = c.enabled ++ [ "nonos-capsule-java-test" ]; }
  ]) dev;
  passes = v: (builtins.tryEval (builtins.deepSeq v true)).success;
  standard = resolve "standard" false;
  guard = x: { embedded = passes (image.embedded x); ready = passes (image.kernelReady x); };
  selftestDev = artifacts (resolve "selftest" true);
  data = pkgs.writeText "dev-scope.json" (builtins.toJSON {
    outputs = map (c: case c (artifacts c).devCapsuleSlugs) dev;
    inherit synthetic;
    releases = map (c: { inherit (c) name; devCapsules = artifacts c ? devCapsules; }) (builtins.filter (c: c.release) all);
    guard = {
      standard = guard standard;
      added = map (f: { feature = f; } // guard (standard // { enabled = standard.enabled ++ [ f ]; }))
        [ "nonos-capsule-tide" "nonos-capsule-spawn-proof" "nonos-capsule-city" "nonos-capsule-records" "nonos-capsule-linux-box" ];
    };
    closure = selftestDev.devCapsuleSlugs;
  });
in
pkgs.runCommand "dev-scope" {
  src = src.paths [ "scripts/check_dev_scope.py" "scripts/dev_scope_selftest.py" "tools/nix/capsules.json" "tools/nix/store.json" "tools/nonos_preflight" ];
  nativeBuildInputs = [ pins.python ];
  image = builtins.unsafeDiscardOutputDependency selftestDev.drvPath;
  set = builtins.unsafeDiscardOutputDependency selftestDev.devCapsules.drvPath;
} ''
  cp -r $src tree && chmod -R u+w tree && cd tree
  python3 scripts/check_dev_scope.py --self-test
  python3 scripts/check_dev_scope.py ${data} $image $set
  touch $out
''
