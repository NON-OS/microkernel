# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
"""What scripts/check_dev_capsule_set.py holds the tree to: each line a release
depends on, each way a release could reach the development set, and the
mutants its self-test makes of them."""

FARM = "(lib.mapAttrsToList (n: v: { name = n; path = v; }) capsules."
# The carried set of a development image and the release kernel guard (ADR 0007).
CARRIED = "carried = cfg: e: !cfg.release && e.dev_only && (builtins.elem e.feature cfg.enabled || storeNames cfg e);"
DEV_CARRIED = "devCarried = cfg: builtins.filter (e: !e.dev_only || carried cfg e) capsules.catalogue;"
RELEASE_ARM = "(if cfg.release then builtins.filter (e: !e.dev_only) capsules.catalogue else image.devCarried cfg)"
SCOPED = 'if not e["dev_only"] or (DEVELOPMENT and e["slug"] in SCOPE)'
# The scope and the trust tree around the store, one contiguous block in order.
BRANCH = ('    release_set.refuse(capsules_out, cfg["release"])\n    if capsules.DEVELOPMENT:\n'
          '        dev_scope.require(capsules_out, capsules.catalogue(), cfg)\n        dev_scope.prune()\n'
          '    else:\n        dev_scope.release_clean()\n    store_fit.store_fits(')
FITS = ('    store_fit.store_fits(cfg["store"], capsules_out, linux_out, capsules.catalogue(), cfg["enabled"], '
        "out, go_entries)\n")
# What must still hold, file by file.
PINS = {
    "tools/nix/image.nix": ["capsuleSet = cfg: if cfg.release then capsules.bySlug else capsules.bySlugDev;",
                            "cp ${(capsuleSet cfg).${e.slug}}/${e.bin} ${e.dir}/", "${placeCapsules cfg}", CARRIED, DEV_CARRIED,
                            "devCapsules = cfg: assert lib.assertMsg (!cfg.release)",
                            'pkgs.linkFarm "nonos-capsules-dev" (map (e: { name = e.slug; path = (capsuleSet cfg).${e.slug}; }) (devCarried cfg))',
                            "assert lib.assertMsg (!cfg.release || dev == [ ])",
                            "      (embedded cfg));\n  kernelReady = cfg: unsealed cfg == [ ];"],
    "tools/nix/artifacts.nix": ["cp ${(image.capsuleSet cfg).${e.slug}}/${e.bin} $out/capsules/", RELEASE_ARM,
                                "// lib.optionalAttrs (!cfg.release) {"],
    "tools/nix/default.nix": [f'capsules = pkgs.linkFarm "nonos-capsules" {FARM[:-len("capsules.")]}releaseCapsules);',
                              "releaseCapsules = lib.filterAttrs (n: _: !(devOnlySlugs ? ${n})) capsules.bySlug;",
                              f'capsules-dev = pkgs.linkFarm "nonos-capsules-dev" {FARM}bySlugDev);'],
    # The seal refuses a release the set by these names (release_set.py).
    "tools/nix/capsules.nix": ['name = "nonos-capsule-${e.slug}${e.suffix or ""}";', 'suffix = "-dev";'],
    "tools/nonos_seal/capsules.py": ['return f"{ATTR}.devCapsules" if DEVELOPMENT else "capsules"', SCOPED],
    "tools/nonos_seal/store.py": ["    dev_scope.refuse_store(groups, wanted, dev_scope.dev_rows())\n    for group in wanted:"],
    "tools/nonos_seal/__main__.py": ['capsules.DEVELOPMENT = not cfg["release"]', BRANCH,
                                     "    if capsules.DEVELOPMENT:\n        capsules.ATTR, capsules.SCOPE = attr, "
                                     "dev_scope.slugs(step, attr)\n    # The Go standard library tests",
                                     'verify.reproduced(step, attr, signed_root.built(elf), efi, capsules_out, cfg["release"])'],
    "tools/nonos_seal/verify.py": ["rebuilt = nix_build(step, capsules.attr())\n    release_set.refuse(rebuilt, release)"],
}
# The set named past capsuleSet, or the seal building one by name, not capsules.attr().
ABSENT = {
    "tools/nix/image.nix": ["capsules.bySlug.", "capsules.bySlugDev.", "shipped cfg.enabled", "(shipped enabled)"],
    "tools/nix/artifacts.nix": ["bySlug", "!e.dev_only || !cfg.release"],
    "tools/nonos_seal/capsules.py": ['"capsules-dev"'],
    "tools/nonos_seal/__main__.py": ['nix_build(step, "capsules'],
    "tools/nonos_seal/verify.py": ['nix_build(step, "capsules'],
    "tools/nonos_seal/enrolled.py": ['nix_build(step, "capsules', '"capsules-dev"'],
}
MUTANTS = [
    ("tools/nix/image.nix", "then capsules.bySlug else capsules.bySlugDev", "then capsules.bySlugDev else capsules.bySlug"),
    ("tools/nix/artifacts.nix", "(image.capsuleSet cfg).${e.slug}", "capsules.bySlugDev.${e.slug}"),
    ("tools/nix/artifacts.nix", "(image.capsuleSet cfg)", "(image.capsuleSet (cfg // { release = false; }))"),
    ("tools/nix/default.nix", f'"nonos-capsules" {FARM[:-len("capsules.")]}releaseCapsules)', f'"nonos-capsules" {FARM}bySlugDev)'),
    ("tools/nix/default.nix", "!(devOnlySlugs ? ${n})) capsules.bySlug;", "!(devOnlySlugs ? ${n})) capsules.bySlugDev;"),
    ("tools/nix/capsules.nix", 'suffix = "-dev";', 'suffix = "";'),
    ("tools/nonos_seal/capsules.py", 'devCapsules" if DEVELOPMENT', 'devCapsules" if not DEVELOPMENT'),
    ("tools/nonos_seal/__main__.py", 'DEVELOPMENT = not cfg["release"]', 'DEVELOPMENT = cfg["release"]'),
    ("tools/nonos_seal/__main__.py", '    release_set.refuse(capsules_out, cfg["release"])\n', ""),
    ("tools/nonos_seal/enrolled.py", "nix_build(step, capsules.attr()), False", 'nix_build(step, "capsules-dev"), False'),
    ("tools/nonos_seal/enrolled.py", "built = nix_build(step, capsules.attr())", 'built = nix_build(step, "capsules")'),
    ("tools/nonos_seal/verify.py", "release_set.refuse(rebuilt, release)", "release_set.refuse(rebuilt, False)"),
    ("tools/nix/artifacts.nix", RELEASE_ARM, RELEASE_ARM.replace("builtins.filter (e: !e.dev_only) capsules.catalogue",
                                                                 "capsules.catalogue")),
    ("tools/nix/image.nix", CARRIED, CARRIED.replace("!cfg.release && ", "")),
    ("tools/nix/image.nix", "!e.dev_only || carried cfg e", "!e.dev_only || true"),
    ("tools/nix/image.nix", "devCapsules = cfg: assert lib.assertMsg (!cfg.release)", "devCapsules = cfg: assert lib.assertMsg true"),
    ("tools/nix/image.nix", "assert lib.assertMsg (!cfg.release || dev == [ ])", "assert lib.assertMsg true"),
    ("tools/nonos_seal/capsules.py", 'f"{ATTR}.devCapsules" if DEVELOPMENT', '"capsules-dev" if DEVELOPMENT'),
    ("tools/nonos_seal/capsules.py", '(DEVELOPMENT and e["slug"] in SCOPE)', "DEVELOPMENT"),
    ("tools/nonos_seal/__main__.py", "        dev_scope.require(capsules_out, capsules.catalogue(), cfg)\n", ""),
    ("tools/nonos_seal/__main__.py", "        dev_scope.prune()\n    else:\n        dev_scope.release_clean()\n" + FITS,
     "    else:\n        dev_scope.release_clean()\n" + FITS + "    if capsules.DEVELOPMENT:\n        dev_scope.prune()\n"),
    ("tools/nonos_seal/__main__.py", "    else:\n        dev_scope.release_clean()\n", ""),
    ("tools/nonos_seal/__main__.py", "        dev_scope.prune()\n    else:\n", "        dev_scope.prune()\n"),
    ("tools/nonos_seal/store.py", "refuse_store(groups, wanted, dev_scope.dev_rows())", "refuse_store(groups, wanted, catalogue)"),
    ("tools/nix/image.nix", "      (embedded cfg));\n  kernelReady", "      (shipped cfg.enabled));\n  kernelReady"),
]
