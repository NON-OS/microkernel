# ADR 0007, plan: the first step, the pins and the mutants

Part of [ADR 0007](0007-dev-set-scoped.md), status accepted with conditions. Everything on this page is proposed unless it cites main. The tests, the flake check, the files of the implementation unit and the booted run are on the [tests](0007-dev-set-scoped-tests.md) page.

## The step that can land first, and what it does alone

`tools/nix/artifacts.nix` copies a `dev_only` capsule only into a build that is not a release and only when its feature is enabled:

```nix
'') (builtins.filter (e: !e.dev_only || (!cfg.release && builtins.elem e.feature cfg.enabled)) capsules.catalogue)}
```

The release guard of today ([`tools/nix/artifacts.nix:83`](../tools/nix/artifacts.nix#L83 "cfg.release")) stays in the filter. Without it, a release configuration enabling one of the four `dev_only` features with no assert in Nix (tide, spawn-proof, city, records; [trust](0007-dev-set-scoped-trust.md)) would copy that capsule into the release artifacts and into `nonos-build.json`, which the release seal records ([`tools/nonos_seal/__main__.py:141-143`](../tools/nonos_seal/__main__.py#L141-L143 "nonos-build.json")).

It touches no trust file and no seal code. Alone it does not remove one build from the seal of a development image: the seal builds `capsules-dev` before anything else ([`tools/nonos_seal/enrolled.py:75`](../tools/nonos_seal/enrolled.py#L75 "nix_build"), [`tools/nonos_seal/enrolled.py:92`](../tools/nonos_seal/enrolled.py#L92 "nix_build")), and that output is every catalogue capsule ([`tools/nix/default.nix:102`](../tools/nix/default.nix#L102 "capsules-dev")). It helps a bare `nix build .#<profile>-dev`, and it is needed by the full change, since the seal builds the artifacts output too ([`tools/nonos_seal/__main__.py:96`](../tools/nonos_seal/__main__.py#L96 "nix_build")). Two cautions. By feature alone it leaves out of the artifacts record the capsules the store carries (shield-vectors, attack, echo, sh, and std-tests, wasm-spec and wasm by `[store]`); the seal packs the store from its own farm ([`tools/nonos_seal/store.py:51`](../tools/nonos_seal/store.py#L51 "by_bin")), not from that record, so no image loses them, but the full change replaces the filter by `devCarried` so the record names what the image carries. And no release line moves: with `cfg.release` true the filter is `!e.dev_only`, the same set as today, whatever `cfg.enabled` holds.

The step moves one pin and adds one mutant in `scripts/dev_capsule_set_pins.py`: the filter line above is pinned for `tools/nix/artifacts.nix`, `!e.dev_only || !cfg.release` goes to `ABSENT` there, and mutant 12 drops `!cfg.release && ` from the filter, which the self-test must refuse. The full change replaces that pin and mutant as below.

## Pins in scripts/dev_capsule_set_pins.py

Main holds 12 mutants, counted from 0 as the self-test prints them; mutants 9 and 10 name the two builds of `tools/nonos_seal/enrolled.py`, and `ABSENT` already holds `nix_build(step, "capsules` there.

Kept as they are: the `capsuleSet` line, the copy line and `${placeCapsules cfg}` of `image.nix`; the copy line of `artifacts.nix`; the three link farm lines of `default.nix` (`capsules-dev` stays for the make lanes); the two `suffix` lines of `capsules.nix`; `capsules.DEVELOPMENT = not cfg["release"]` and the `verify.reproduced` call of `__main__.py`; the rebuild and refusal of `verify.py`; mutants 0 to 5 and 7 to 11.

Moved:

| File | Today | Proposed |
|---|---|---|
| `tools/nonos_seal/capsules.py` | `return "capsules-dev" if DEVELOPMENT else "capsules"` | `return f"{ATTR}.devCapsules" if DEVELOPMENT else "capsules"` |
| mutant 6 | `if DEVELOPMENT` to `if not DEVELOPMENT` | `devCapsules" if DEVELOPMENT` to `devCapsules" if not DEVELOPMENT`, so it changes one line |
| `tools/nonos_seal/__main__.py` | `release_set.refuse(capsules_out, cfg["release"])` alone | the block below, one contiguous string with that line first; mutant 8 still removes its first line |

The block of `__main__.py`, after `current_capsules` and pinned as one multi-line string, so a reordering fails the pin as well as a removal:

```python
    release_set.refuse(capsules_out, cfg["release"])
    if capsules.DEVELOPMENT:
        dev_scope.require(capsules_out, capsules.catalogue(), cfg)
        dev_scope.prune()
    else:
        dev_scope.release_clean()
    store_fit.store_fits(
```

Before `go_tests.prepare`, which reads the catalogue ([`tools/nonos_seal/go_tests.py:80`](../tools/nonos_seal/go_tests.py#L80 "capsules.catalogue()")), a second pinned block sets the scope:

```python
    if capsules.DEVELOPMENT:
        capsules.ATTR, capsules.SCOPE = attr, dev_scope.slugs(step, attr)
```

`__main__.py` is 113 lines; these add seven, and the functions live in `dev_scope.py`, so it stays at most 125. The block puts `release_clean` after the release refusal ([`tools/nonos_seal/__main__.py:98`](../tools/nonos_seal/__main__.py#L98 "release_set.refuse")) and before `store_fit.store_fits` ([`tools/nonos_seal/__main__.py:104`](../tools/nonos_seal/__main__.py#L104 "store_fits")), so before `chain.kernel` ([`tools/nonos_seal/__main__.py:108`](../tools/nonos_seal/__main__.py#L108 "chain.kernel")) and `verify.ledger` ([`tools/nonos_seal/__main__.py:136`](../tools/nonos_seal/__main__.py#L136 "verify.ledger")). Its refusal names the slug and the path, says that a development seal in this checkout left it (`make seal PROFILE=<profile>`, the recon-lab lane), and says what to do: restore the trust tree with `git restore --source=HEAD --staged --worktree nonos-data/trust`, and seal development images with `tools/nonos-dev-image`, which seals in `target/dev/tree`.

New pins:

- `tools/nix/image.nix`: `carried = cfg: e: !cfg.release && e.dev_only && (builtins.elem e.feature cfg.enabled || storeNames cfg e);`, `devCarried = cfg: builtins.filter (e: !e.dev_only || carried cfg e) capsules.catalogue;`, `devCapsules = cfg: assert lib.assertMsg (!cfg.release)`, `pkgs.linkFarm "nonos-capsules-dev" (map (e: { name = e.slug; path = (capsuleSet cfg).${e.slug}; }) (devCarried cfg))`, and the release kernel guard of `embedded`, `assert lib.assertMsg (!cfg.release || dev == [ ])`. `unsealed` takes the configuration and reads `embedded`, so `kernelReady` reads it too: `(embedded cfg));` closes `unsealed = cfg:`, and `kernelReady = cfg: unsealed cfg == [ ];` follows; the three callers, [`tools/nix/artifacts.nix:31`](../tools/nix/artifacts.nix#L31 "image.unsealed cfg") and [`tools/nix/image.nix:183`](../tools/nix/image.nix#L183 "unsealed cfg"), [`tools/nix/image.nix:208`](../tools/nix/image.nix#L208 "unsealed cfg"), pass `cfg`. `storeNames` matches a file of a chosen group against the ELF, `cert`, `manifest` and `trailer` of the row and the prefix `target/upstream-${e.slug}/`, so the pack of java-test, which names no manifest, is carried.
- `tools/nix/artifacts.nix`: `(if cfg.release then builtins.filter (e: !e.dev_only) capsules.catalogue else image.devCarried cfg)` and `// lib.optionalAttrs (!cfg.release) {`.
- `tools/nonos_seal/capsules.py`: `if not e["dev_only"] or (DEVELOPMENT and e["slug"] in SCOPE)`.
- `tools/nonos_seal/store.py`: `dev_scope.refuse_store(groups, wanted, dev_scope.dev_rows())` as the first line after `wanted` is complete, before the loop that resolves entries ([`tools/nonos_seal/store.py:88`](../tools/nonos_seal/store.py#L88 "for group in wanted")).
- `ABSENT`: `"capsules-dev"` in `capsules.py` and `enrolled.py`; `!e.dev_only || !cfg.release` in `artifacts.nix`; `shipped cfg.enabled` and `(shipped enabled)` in `image.nix`, so no reader there, `unsealed` among them, takes the shipped set past `embedded`; `capsules.bySlugDev.` in `image.nix` stays absent, so `devCapsules` takes members through `capsuleSet`. `shipped` stays exported for one reader outside `image.nix`, the static release trust check, which passes the slugs the release profiles ship to `scripts/check_release_trust.py` and builds no kernel ([`tools/nix/checks.nix:490`](../tools/nix/checks.nix#L490 "image.shipped c.enabled")); that script already refuses a `dev_only` slug among them.

## New mutants, each refused by the self-test

Mutant 12 of the first step is replaced; after the full change the list continues from 12:

| Index | File | Mutant |
|---|---|---|
| 12 | `artifacts.nix` | the release arm `builtins.filter (e: !e.dev_only) capsules.catalogue` to `capsules.catalogue` |
| 13 | `image.nix` | `carried` without `!cfg.release && ` |
| 14 | `image.nix` | `devCarried` with `true` for `carried cfg e` |
| 15 | `image.nix` | the `assert` of `devCapsules` to `assert lib.assertMsg true` |
| 16 | `image.nix` | the guard of `embedded` to `assert lib.assertMsg true` |
| 17 | `capsules.py` | `attr()` back to `"capsules-dev"` |
| 18 | `capsules.py` | `(DEVELOPMENT and e["slug"] in SCOPE)` to `DEVELOPMENT` |
| 19 | `__main__.py` | the `dev_scope.require` line removed |
| 20 | `__main__.py` | `dev_scope.prune()` moved after `store_fit.store_fits(` |
| 21 | `__main__.py` | `    else:\n        dev_scope.release_clean()\n` removed |
| 22 | `__main__.py` | `release_clean` moved under `DEVELOPMENT`: the `else:` line removed, so the call follows `prune` |
| 23 | `store.py` | `dev_scope.dev_rows()` to `catalogue` in the `refuse_store` call |
| 24 | `image.nix` | `(embedded cfg));` of `unsealed` back to `(shipped cfg.enabled));` |

Mutants 19 to 22 fail the contiguous pin; the host tests of the [tests](0007-dev-set-scoped-tests.md) page catch the same changes by behaviour.
