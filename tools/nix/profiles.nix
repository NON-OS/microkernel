# Each profile resolved as config.nix resolves it, for the image and for its
# development twin: the kernel features enabled, whether it is a release, its
# name and its store options. tools/nonos_preflight writes it to
# tools/nix/profiles.json, which the preflight reads with no nix at all.
{ root, lib }:
let
  cfg = import (root + "/tools/nix/config.nix") { inherit lib root; };
  one = r: { inherit (r) enabled release name; store = r.store; };
in
lib.mapAttrs (n: _: {
  image = one (cfg.resolve (cfg.file // { profile = n; }));
  dev = one (cfg.resolve (cfg.file // { profile = n; dev = true; }));
}) cfg.profiles
