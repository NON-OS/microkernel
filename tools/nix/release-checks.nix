# The release checks of the flake: no release capsule carries the names of the
# local test chain (P5), and a development image builds only the capsules it
# carries (ADR 0007).
{ pkgs, lib, pins, src, capsules, config, image, artifacts }:
{
  release-names = import ./release_names.nix { inherit pkgs lib capsules; };
}
# It reads the image derivations, and on macOS their whole closure goes into
# the sandbox profile, past the size the sandbox accepts. The image is a
# Linux build.
// lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
  dev-scope = import ./dev-scope.nix { inherit pkgs lib pins src capsules config image artifacts; };
}
