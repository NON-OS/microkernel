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
[`tools/nonos_image_twice/rebuild.py:66`](../../tools/nonos_image_twice/rebuild.py#L66 "plan")).
Each output that differs is named with each file in it that does.

Every key the copy signs with must be the same file in both builds. make
makes the kernel ML-DSA-65 seed, `KERNEL_MLDSA65_KEY`, by default
`kernel_mldsa65.seed` under `KEYS_DIR`
([`mk/00-config.mk:86-87`](../../mk/00-config.mk#L86-L87 "KERNEL_MLDSA65_PREFIX")),
whenever it is missing
([`mk/10-qemu.mk:185-188`](../../mk/10-qemu.mk#L185-L188 "KERNEL_MLDSA65_KEY")), so a clean that removes it, `git clean -x` for one,
signs the kernel with a new key, the loader embeds the new public key, and
the loader root changes with it. Keep that seed with `.keys`, or name one
with `KERNEL_MLDSA65_KEY`. `tools/nonos-image-twice` hashes every file under
the `.keys` of the copy and `nonos-bootloader/keys` after each build and names
any that differs.
