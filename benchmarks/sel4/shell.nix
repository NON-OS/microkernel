# The shell the seL4 build runs in: what sel4bench needs on the build
# machine, from the nixpkgs the repository's flake.lock pins, so this shell
# moves only when the tree's own pin does and the top-level flake gains
# nothing. Only flake.lock is read: nixpkgs is fetched by the revision and
# hash it records, never by copying the checkout, which holds build output.
#
#   nix-shell benchmarks/sel4/shell.nix --run 'python3 benchmarks/sel4/run.py --pins PINS'
let
  lock = builtins.fromJSON (builtins.readFile ../../flake.lock);
  locked = lock.nodes.${lock.nodes.root.inputs.nixpkgs}.locked;
  nixpkgs = builtins.fetchTarball {
    url = "https://github.com/${locked.owner}/${locked.repo}/archive/${locked.rev}.tar.gz";
    sha256 = locked.narHash;
  };
  pkgs = import nixpkgs { system = builtins.currentSystem; };
in
pkgs.mkShell {
  packages = [
    pkgs.cmake
    pkgs.ninja
    pkgs.gcc
    pkgs.cpio
    pkgs.libxml2 # xmllint
    pkgs.protobuf # protoc, for nanopb
    pkgs.qemu
    (pkgs.python3.withPackages (p: [
      p.jinja2
      p.ply
      p.pyelftools
      p.lxml
      p.six
      p.future
      p.pyyaml
      p.jsonschema
      p.libarchive-c
      p.protobuf
    ]))
  ];
}
