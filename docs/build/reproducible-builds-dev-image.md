# Reproducible builds: a development image built twice

Why a development image built twice differs, which tooling differences are gone, and what is left; part of [Reproducible builds](reproducible-builds.md).

## A development image built twice

A development image (`make dev-image`, [Seal](seal.md)) is sealed too, so it
falls past the boundary, but three of its differences came from the tooling
rather than from signing, and are gone:

- the stick GPT drew a fresh disk and ESP GUID on each run; each is now a
  name-based UUID over the files of the ESP (`tools/nonos_seal/gpt_ids.py`);
- the trust anchor and publisher keys of the copy were made anew on each run; a
  pair already made is now kept (`NONOS_SCRATCH_KEEP` in
  `nonos-ci/scratch-trust-bootstrap.sh`);
- the copy was committed at the time of the clock, and the kernel names that
  commit; it is now dated at `tools/nix/source-date-epoch`.

The draws of the seal itself are gone too. The pad seed and proof
blinding of the enrollment are derived under the enroll key
([Deterministic signing and enrollment](../security/signing-determinism-derivation.md#the-draws-of-the-enrollment-derived)),
every ML-DSA-65 signature, release and manifest alike, takes the FIPS 204
deterministic mode, and every P-256 approval takes the RFC 6979 nonce
([P-256 approvals](../security/signing-determinism-derivation.md#p-256-approvals-rfc-6979)).
With the same commit, keys and inputs, a sealed image rebuilds to the same
bytes; what no build reproduces is the enrollment of a machine at install
time.
`make twice PROFILE=<profile>` runs `tools/nonos-image-twice`, which seals a
profile development image twice and, when the two differ, names each region
that does (the GPT, a partition by name, or the space outside them);
`--compare A B` does the same for two images already built. A second seal
alone would take every artifact from the Nix store, where the first build
left it under its input hash, and compare the first build with itself. So
between the two seals every derivation of the image that this machine
built, or fetched from a cache other than the public one, is built again by
`nix-store --realise --check`, which fails when an output comes out other
bytes; the walk stops at fixed-output derivations and at outputs the public
cache signed (`plan`,
[`tools/nonos_image_twice/rebuild.py:70`](../../tools/nonos_image_twice/rebuild.py#L70 "plan")).
Each output that differs is named with each file in it that does, and in a
NONOS-TOOLS pack each file inside the pack.
`tools/nonos-image-twice --packs` builds no image: it builds the upstream
of each pack `tools/nix/store.json` lays in NONOS-TOOLS (java-test, r-test)
and builds it again with `--check`. The kernel bakes the records of those
packs from the capsule that carries each, the output the seal packs from,
so one seal reads one pack; a pack that is not the same bytes twice still
gives another image each build, and this names it on one build of each.
`tools/nonos-image-twice --release <profile>` does the same for a release,
with no key and no image: it builds the flake output of the profile, which
is everything the seal signs and lays (the kernel, the loader, each
capsule, the Linux userland, the firmware and the SBOM), then every
derivation of it this machine built a second time, and names each file
that differs. The sha256 of every file goes to
`target/image-twice/release-<profile>.json`, so two machines can compare
theirs. The whole of `standard` is about 1,850 derivations; `--attr` takes
single outputs instead (`capsule-calculator`, `upstream-r-test`) on a
machine without that disk. A shallow clone, as CI checks out, is passed to
Nix as one, or it looks for history the clone does not hold.

Every key the copy signs with must be the same file in both builds. make
makes the kernel ML-DSA-65 seed, `KERNEL_MLDSA65_KEY`, by default
`kernel_mldsa65.seed` under `KEYS_DIR`
([`mk/00-config.mk:104-105`](../../mk/00-config.mk#L104-L105 "KERNEL_MLDSA65_PREFIX")),
whenever it is missing
([`mk/10-qemu.mk:200-203`](../../mk/10-qemu.mk#L200-L203 "KERNEL_MLDSA65_KEY")), so a clean that removes it, `git clean -x` for one,
signs the kernel with a new key, the loader embeds the new public key, and
the loader root changes with it. Keep that seed with `.keys`, or name one
with `KERNEL_MLDSA65_KEY`. `tools/nonos-image-twice` hashes every file under
the `.keys` of the copy and `nonos-bootloader/keys` after each build and names
any that differs.

## What comes before signing, built twice without keys

`tools/nonos-repro-twice` builds twice, from two `git archive` trees of
one commit, what needs no key: every capsule cargo builds from source with
no std
([`tools/nonos_repro_twice/__init__.py:67`](../../tools/nonos_repro_twice/__init__.py#L67 "capsules")).
The first build runs with `SOURCE_DATE_EPOCH` unset, the second with the
commit time, each with its own time zone, locale and umask, and the second
starts with no cargo state of the first. It prints
`REPRO: <n> files identical` and exits 0 when every file came out twice
and the same, and names each file that did not.

### A quick check

To check a change for reproducibility in a couple of minutes, build four
named capsules twice instead of all of them:

```
tools/nonos-repro-twice --quick
```

`--quick` builds a program with no services, the file service, a driver
and an app of the toolkit
([`tools/nonos_repro_twice/__init__.py:148`](../../tools/nonos_repro_twice/__init__.py#L148 "QUICK")),
from two clean trees of `HEAD`, and compares each file the two builds make
by sha256, so a pass means the bytes are the same. It needs no key, and
the kernel is left out unless `NONOS_SIGNING_KEY` names a key file. It
prints `REPRO: 4 files identical` and exits 0, or names each file that
differs and exits 1. `--rev REV` checks another commit, and `--only SLUG
...` names the capsules to build in place of the four.

Both trees sit at one path, as the flake builds every derivation at one
path ([`tools/nonos-repro-twice:54`](../../tools/nonos-repro-twice#L54 "TREES")).
Cargo names each path dependency outside a capsule's own workspace, such as
`../libc`, by its absolute path, so two checkouts at different paths give
different crate hashes and most capsules other bytes; `--apart` builds the
second tree at another path and shows which.

The kernel ELF is built too when `NONOS_SIGNING_KEY` names a key file,
since a release kernel signs its manifest as it builds. Both kernels take the
commit time as `SOURCE_DATE_EPOCH`, as make and nix give it: the manifest
holds that time, and a kernel built without it holds 0
([`tools/nonos_repro_twice/__init__.py:96-103`](../../tools/nonos_repro_twice/__init__.py#L96-L103 "kernel_env")). The loader embeds
the public keys and the kernel attest root, so it and the sealed image are
compared on the machine that holds the keys, with `make twice` above.

With no key, `--unsigned-kernel` builds the release kernel twice with a
zero signature: the release settings of `Cargo.toml`, given to the dev
profile, since `build.rs` signs whatever cargo names release and refuses
one with no key
([`tools/nonos_repro_twice/__init__.py:48-59`](../../tools/nonos_repro_twice/__init__.py#L48-L59 "UNSIGNED_RELEASE")).
That kernel is the release kernel but for the 64 bytes of `.nonos.sig`,
which hold zeros in place of the Ed25519 signature of the manifest; the
signature is deterministic, so one key over one manifest gives one kernel.

On the machine that holds the keys:

1. `tools/nonos-repro-twice` with `NONOS_SIGNING_KEY` naming the key
   file: every capsule and the kernel ELF, `REPRO: <n> files identical`.
2. `make twice PROFILE=<profile>`: the loader, every derivation and the
   sealed image, exit 0.
