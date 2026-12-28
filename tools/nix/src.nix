# What each build is allowed to see. A derivation gets only the part of the
# tree it reads, so an edit to the docs rebuilds nothing and an edit to the
# kernel does not rebuild the capsules.
{ lib }:
let
  fs = lib.fileset;
  root = ../..;
  at = p: root + "/${p}";
  maybe = p: fs.maybeMissing (at p);

  # What each cargo build reads, from tools/nix/inputs.py: the crates its
  # path dependencies reach, the files its #[path], include_bytes! and other
  # path literals name, and the .cargo directories on the way up. An edit
  # reaches a build only through one of those, so an edit to the docs
  # rebuilds nothing, an edit to one capsule rebuilds that capsule and the
  # image, and a proof reruns only for its crate and the sources it mounts.
  inputs = lib.importJSON ./inputs.json;

  # Markdown is for people. No build reads it unless its Rust names the file.
  md = fs.fileFilter (f: f.hasExt "md") root;

  crateWithout =
    dir: extra: without:
    let
      e = inputs.${dir} or (throw "tools/nix/inputs.json has no entry for ${dir}: add it to ROOTS in tools/nix/inputs.py and run that");
      read = fs.difference (fs.unions (map at e.include)) (fs.unions ([ md ] ++ map at e.exclude ++ map maybe without));
    in
    # e.md: the markdown its Rust names, and the files it names inside a
    # nested crate it does not otherwise read.
    # e.signed: what the seal writes and stages under nonos-data/ before it
    # builds (the market index, the model catalogue, the trust commit), taken
    # when present: they are not committed on a fresh clone, and a capsule
    # built without them embeds an empty catalogue.
    fs.toSource { inherit root; fileset = fs.unions ([ read ] ++ map at (e.md ++ extra) ++ map maybe (e.signed or [ ])); };
  crate = dir: extra: crateWithout dir extra [ ];

  # The checks read the tree the way a reviewer does: everything but the
  # media, the screenshots and the wallpapers. Each is maybe-missing, so a
  # path dropped from the tree (the films went with the media/ removal) must
  # not break the fileset.
  everything = fs.difference root (fs.unions [
    (maybe "media")
    (maybe "screenshots")
    (maybe "wallpapers")
  ]);

  # The source of the flake is already the tracked files only.
  set = name: files: fs.toSource { inherit root; fileset = files; };

  # The walks of booted rows (tools/nonos-drive): a recipe that builds a
  # runtime from its folder never reads them, so an edit to a walk rebuilds no
  # runtime. A walk named on its own is kept; tools/nix/test_recipe_sources.py
  # holds that nothing in a recipe's source names one it leaves out.
  walks = fs.fileFilter (f: f.hasExt "steps") root;
  recipeOf = files: fs.unions (map (p: if lib.hasSuffix ".steps" p then at p else fs.difference (at p) walks) files);
in
{
  # crateWithout: the source of a crate less some of what it reads, for a build
  # that must not depend on them (the kernel object, without the capsule
  # pieces the seal rewrites).
  inherit crate crateWithout;
  # A few named files, for a build that reads nothing else of the tree.
  paths = files: fs.toSource { inherit root; fileset = fs.unions (map at files); };
  # The source of a recipe built from whole folders: the files named, less the
  # walks inside them.
  recipe = files: fs.toSource { inherit root; fileset = recipeOf files; };
  inherit recipeOf;
  everything = fs.toSource { inherit root; fileset = everything; };
  busybox = set "busybox" (fs.unions [
    (at "tools/nonos-busybox-build")
    (at "userland/capsule_linux/guests/busybox.config")
  ]);
  # The build of one Linux program: the driver, its own recipe, and the files that
  # recipe names. The pins it fetches come in a sources.txt of their own
  # (tools/nix/userland.nix), so no other program edit or pin reaches it.
  userlandScripts = name: files: set "linux-${name}" (fs.unions ([
    (at "tools/nonos-linux-userland-build")
    (at "tools/nonos-zig")
    (at "tools/linux-userland/${name}.sh")
    (at "tools/linux-userland/licences.txt")
  ] ++ map at files));
  inherit root;
}
