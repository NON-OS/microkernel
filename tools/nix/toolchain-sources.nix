# The store path of the source of each line of toolchain.txt, as name=path
# words for `source_licences --toolchain`: the rust toolchain itself (its
# dist ships its licence files), the source each nixpkgs tool is built
# from, and each flake input.
{ flake }:
let
  self = builtins.getFlake flake;
  pkgs = import self.inputs.nixpkgs { system = builtins.currentSystem; overlays = [ (import self.inputs.rust-overlay) ]; };
  pins = import (self + "/tools/nix/pins.nix") { inherit pkgs self; lib = pkgs.lib; };
  paths = {
    rust = pins.rust;
    cmake = pins.cmake.src;
    clang = pins.llvm.clang-unwrapped.src;
    python = pins.python.src;
  } // builtins.mapAttrs (_: i: i.outPath) self.inputs;
in
builtins.concatStringsSep " " (pkgs.lib.mapAttrsToList (n: p: "${n}=${p}") paths)
