# The builds an image reaches that no other check does: the capsules built
# again with their development features, the kernel and its twin of the core
# profile, the boot aggregate and the stark-enroll tool that proves it, and
# the loader of each kind the profiles boot. Each is the derivation the image
# itself builds, so a push builds it on GitHub before an image needs it. The
# assembly of each image is left to the image.
{ lib, config, capsules, image }:
let
  profiles = builtins.attrNames config.profiles;
  profile = p: config.resolve (config.file // { profile = p; });
  twin = p: config.resolve (config.file // { profile = p; dev = true; });
  # The loader is built from its kind alone (image.nix bootloader).
  loaders = lib.unique (map (p: (profile p).loader) profiles);
in
lib.listToAttrs (map (e: lib.nameValuePair "capsule-${e.slug}-dev" capsules.bySlugDev.${e.slug}) capsules.withDev)
// lib.listToAttrs (map (l: lib.nameValuePair "bootloader-${l}" (image.bootloader { loader = l; })) loaders)
// {
  kernel-core = image.kernel (profile "core");
  kernel-core-dev = image.kernel (twin "core");
  boot-aggregate = image.bootAggregate;
  host-stark-enroll = image.hostTools.stark-enroll;
}
