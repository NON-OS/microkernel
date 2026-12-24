# The software bill of materials: every input the build reads, by version and
# hash, in CycloneDX 1.5. It is computed from the pins themselves (the lock
# files, sources.txt, git-sources.json and flake.lock), so it lists what the
# build is held to rather than what one run happened to fetch, and it is the
# same file on every machine. Each registry crate then gets the licence its own
# manifest declares, read at build time from the tarball its lock pins
# (tools/nonos_sbom/licences.py), or for a git crate from the tree its lock pins.
{ pkgs, lib, pins, userland, capsules, lockFiles, self, gitTree }:
let
  packagesOf = f: builtins.filter (p: p ? source) ((builtins.fromTOML (builtins.readFile f)).package or [ ]);
  all = lib.concatMap packagesOf lockFiles;
  crates = builtins.attrValues (builtins.listToAttrs (map (p: lib.nameValuePair "${p.name}@${p.version}@${p.source}" p) all));

  # The same fixed output vendor.nix fetches, so no crate is fetched twice.
  registry = builtins.filter (p: lib.hasPrefix "registry+" p.source) crates;
  tarballs = builtins.listToAttrs (map (p: lib.nameValuePair "${p.name}@${p.version}" (pkgs.fetchurl {
    name = "crate-${p.name}-${p.version}.tar.gz";
    url = "https://static.crates.io/crates/${p.name}/${p.name}-${p.version}.crate";
    sha256 = p.checksum;
  })) registry);
  # A git crate's licence is read from the tree vendor.nix vendors it from.
  gitCrates = builtins.filter (p: lib.hasPrefix "git+" p.source) crates;
  trees = lib.filterAttrs (_: t: t != null) (builtins.listToAttrs (map (p: lib.nameValuePair "${p.name}@${p.version}"
    (gitTree (lib.last (lib.splitString "#" p.source)))) gitCrates));
  reader = builtins.path { path = self + "/tools/nonos_sbom"; name = "nonos_sbom"; };

  crate =
    p:
    let
      git = builtins.match "git\\+([^?#]+).*#(.*)" p.source;
    in
    {
      type = "library";
      name = p.name;
      version = p.version;
      purl = "pkg:cargo/${p.name}@${p.version}";
    }
    // (if git == null then {
      hashes = [ { alg = "SHA-256"; content = p.checksum; } ];
    } else {
      externalReferences = [ { type = "vcs"; url = "${builtins.head git}#${builtins.elemAt git 1}"; } ];
    });

  # A pin of sources.txt: its version is the commit of a git pin, or the one
  # its file name carries. A tarball's hash is the SHA-256 of the file, given
  # in hex or as SRI; a git pin's is the NAR hash of the tree it checks out,
  # which is no file hash, so it goes in a property.
  versionOf = url:
    let
      git = builtins.match "git\\+.*@([0-9a-f]+)" url;
      base = builtins.head (lib.splitString "?" (baseNameOf url));
      go = builtins.match ".*/@v/v([^/]+)\\.(zip|mod)" url;
      dotted = builtins.match ".*[^0-9.]([0-9]+(\\.[0-9]+)+).*" "-${base}";
      dated = builtins.match ".*([0-9]{4}-[0-9]{2}-[0-9]{2}).*" base;
      plain = builtins.match "[^0-9]*-([0-9]+)[^0-9]*" base;
      inPath = builtins.match ".*[^0-9.]([0-9]+(\\.[0-9]+)+).*" url;
    in
    if git != null then builtins.head git
    else if go != null then builtins.head go
    else if dotted != null then builtins.head dotted
    else if dated != null then builtins.head dated
    else if plain != null then builtins.head plain
    else if inPath != null then builtins.head inPath
    else null;
  fileHash = h:
    if builtins.match "[0-9a-f]{64}" h != null then h
    else if lib.hasPrefix "sha256-" h then builtins.convertHash { hash = h; toHashFormat = "base16"; }
    else null;
  source = n: s: let git = lib.hasPrefix "git+" s.url; v = versionOf s.url; in {
    type = if lib.hasPrefix "zig-" n || lib.hasPrefix "cmake-" n then "application" else "library";
    name = n;
    externalReferences = [ { type = "distribution"; url = s.url; } ];
  } // lib.optionalAttrs (v != null) { version = v; }
  // lib.optionalAttrs ((s.licence or "") != "" && s.licence != "NOASSERTION") {
    licenses = [ { expression = s.licence; } ];
  }
  // lib.optionalAttrs (!git && fileHash s.hash != null) {
    hashes = [ { alg = "SHA-256"; content = fileHash s.hash; } ];
  } // lib.optionalAttrs git {
    properties = [ { name = "nix:narHash"; value = s.hash; } ];
  };
  # The firmware the image lays beside the loader (firmware.nix): each file of
  # linux-firmware at the pinned commit, by the sha256 firmware.json holds,
  # under the licence file the same commit ships with it.
  firmwarePin = lib.importJSON (self + "/tools/nix/firmware.json");
  firmwareUrl = path: "https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/plain/${path}?id=${firmwarePin.commit}";
  firmware = f: {
    type = if lib.hasPrefix "LICENSES/" f.path then "file" else "firmware";
    name = "linux-firmware/${f.path}";
    version = firmwarePin.commit;
    hashes = [ { alg = "SHA-256"; content = f.sha256; } ];
    externalReferences = [ { type = "distribution"; url = firmwareUrl f.path; } ];
    licenses = [ { license = { name = "LICENCE.mediatek"; url = firmwareUrl "LICENSES/LICENCE.mediatek"; }; } ];
  };

  lock = lib.importJSON (self + "/flake.lock");
  # The licence of each tool and input, as tools/nix/toolchain.txt reads it
  # from its own files (nonos_sbom.source_licences --toolchain).
  toolLicence = lib.listToAttrs (map (l: let w = lib.filter (x: x != "") (lib.splitString " " l); in
      lib.nameValuePair (builtins.head w) (builtins.head (lib.splitString ":" (lib.concatStringsSep " " (lib.drop 1 w)))))
    (lib.filter (l: l != "" && !(lib.hasPrefix "#" l)) (lib.splitString "\n" (builtins.readFile ./toolchain.txt))));
  withTool = n: c: c // lib.optionalAttrs (toolLicence.${n} != "NOASSERTION") {
    licenses = [ { expression = toolLicence.${n}; } ];
  };
  flakeInput = n: v: withTool n {
    type = "framework";
    name = n;
    version = v.locked.rev;
    externalReferences = [ { type = "vcs"; url = "https://github.com/${v.locked.owner}/${v.locked.repo}"; } ];
    properties = [ { name = "nix:narHash"; value = v.locked.narHash; } ];
  };

  toolchain = map (c: withTool c.name c) [
    { type = "application"; name = "rust"; version = pins.rust.version; properties = [ { name = "pin"; value = "rust-toolchain.toml"; } ]; }
    { type = "application"; name = "cmake"; version = pins.cmake.version; }
    { type = "application"; name = "clang"; version = pins.llvm.clang-unwrapped.version; }
    { type = "application"; name = "python"; version = pins.python.version; }
  ];

  bom = {
    bomFormat = "CycloneDX";
    specVersion = "1.5";
    version = 1;
    metadata = {
      component = { type = "operating-system"; name = "nonos"; version = lib.removeSuffix "\n" (builtins.readFile (self + "/VERSION")); };
      properties = [ { name = "nonos:inputs"; value = "Cargo.lock files, tools/nix/sources.txt, tools/nix/git-sources.json, tools/nix/firmware.json, flake.lock"; } ];
    };
    components = map crate crates
      ++ lib.mapAttrsToList source userland.sources
      # and those a build pins inline (capsules.nix, userland.nix).
      ++ lib.mapAttrsToList source (capsules.pinnedSources // userland.pinnedSources)
      ++ map firmware firmwarePin.files
      ++ lib.mapAttrsToList flakeInput (lib.filterAttrs (n: v: v ? locked) lock.nodes)
      ++ toolchain;
  };
  # A darwin build writes every input path into one sandbox profile of at most
  # 64 KiB, which the tarballs of every crate outgrow, so the licences are read
  # a slice of crates at a time and merged (tools/nonos_sbom/merge.py).
  size = 200;
  slices = lib.genList (i: lib.sublist (i * size) size crates) ((builtins.length crates + size - 1) / size);
  keyOf = p: "${p.name}@${p.version}";
  licensed = i: part: let keys = map keyOf part; in pkgs.runCommand "nonos-sbom-licences-${toString i}" {
    nativeBuildInputs = [ pins.python ];
    bom = builtins.toJSON { components = map crate part; };
    tarballs = builtins.toJSON (lib.getAttrs (builtins.filter (k: tarballs ? ${k}) keys) tarballs);
    trees = builtins.toJSON (lib.getAttrs (builtins.filter (k: trees ? ${k}) keys) trees);
    passAsFile = [ "bom" "tarballs" "trees" ];
  } ''
    mkdir -p py && cp -r ${reader} py/nonos_sbom
    PYTHONPATH=py python3 -m nonos_sbom.licences "$bomPath" "$tarballsPath" "$treesPath" $out
  '';
in
pkgs.runCommand "nonos.cdx.json" {
  nativeBuildInputs = [ pins.python ];
  bom = builtins.toJSON bom;
  passAsFile = [ "bom" ];
} ''
  mkdir -p py && cp -r ${reader} py/nonos_sbom
  PYTHONPATH=py python3 -m nonos_sbom.merge "$bomPath" $out ${lib.concatStringsSep " " (lib.imap0 licensed slices)}
''
