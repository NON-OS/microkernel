# The development mirror

A development image can install the catalogue Linux apps from a mirror on
the machine that boots it, where [Tor](../overview/glossary-stark-proof.md#tor-network) cannot be reached. No release image can.

## Release builds never dial a mirror directly

Every download a release image makes goes through `nonos_route_link`, over
the network the person chose; installs go over Tor. The one other way out
capsule_linux has, a mirror on the local network dialled directly by
address, compiles only with its `dev-mirror` cargo feature:

- the direct dial itself (`net/raw.rs`, `net/raw_io.rs`, `install/http/direct.rs`; [net/mod.rs](../../userland/capsule_linux/src/linux/net/mod.rs#L56 "raw"), [install/http/mod.rs](../../userland/capsule_linux/src/linux/install/http/mod.rs#L25 "direct"))
  and the test of a private address (`net/route.rs`, `is_local`, [route.rs](../../userland/capsule_linux/src/linux/net/route.rs#L24 "is_local"));
- the branch of a GET that takes it (`install/http/get.rs`, [get.rs](../../userland/capsule_linux/src/linux/install/http/get.rs#L27 "dev-mirror")) and the skipped
  wait for Tor (`install/http/reach.rs`, [reach.rs](../../userland/capsule_linux/src/linux/install/http/reach.rs#L43 "local")).

A build stops when a setting would name a mirror it should not
(`userland/capsule_linux/build/mirror_fence.rs`, [refused](../../userland/capsule_linux/build/mirror_fence.rs#L37 "refused")):

- `NONOS_ALPINE_MIRROR` set to anything, in any build. The Alpine mirror is
  compiled in (`install/mirror.rs`, `AT`): the Alpine CDN by name ([AT](../../userland/capsule_linux/src/linux/install/mirror.rs#L28 "AT")), or, with
  `dev-mirror`, `10.0.2.2:8080` ([AT](../../userland/capsule_linux/src/linux/install/mirror.rs#L30 "AT")).
- Without the feature, `NONOS_DEB_MIRROR`, `NONOS_PACMAN_MIRROR` or
  `NONOS_PACKAGE_MIRROR` set to a private or link-local address. A named
  mirror still goes over the route layer.

`scripts/check_dev_mirror.py`, run with the static checks ([`nonos-ci/run-static-checks.sh:5152`](../../nonos-ci/run-static-checks.sh#L5152 "check_dev_mirror")), fails when a piece
of the direct path or the development address loses its
`#[cfg(feature = "dev-mirror")]`, or when the feature is a default or is in
`tools/nix/capsules.json`. It holds `install-fast-route`, its direct
route for app image chunks, to the same rules: `install/image/fast.rs` only
under that feature, the two pieces both paths share (`raw_io`,
`KIND_STREAM`) under one of the two, and the feature in no default and no
release build until the project signs it off. Its `--self-test`
shows each rule catches a decoy ([self_test](../../scripts/check_dev_mirror.py#L112 "self_test")). The proofs are
`userland/capsule_linux_proofs/src/tests/install/mirror_fence_tests.rs`, with
the mutants in `verification/host_mutants/dev-mirror.json`.

## Which images have it

A development image only. The `Capsule.mk` of capsule_linux lists `dev-mirror` in
`CAPSULE_DEV_CARGO_FEATURES` ([Capsule.mk](../../userland/capsule_linux/Capsule.mk#L61 "CAPSULE_DEV_CARGO_FEATURES")). That puts it in `tools/nix/capsules-dev.json`,
never in `capsules.json`, so only the development capsule set builds
capsule_linux with it (`capsuleSet` in `tools/nix/image.nix`, [capsuleSet](../../tools/nix/image.nix#L94 "capsuleSet"), which the
carried set of every `<profile>-dev` image, `devCapsules` ([devCapsules](../../tools/nix/image.nix#L109 "devCapsules")), takes its members
from). Every release image takes the release set (`tools/nix/image.nix`,
`capsuleSet`), and a release seal handed the development set refuses it
(`tools/nonos_seal/release_set.py`, [release_set.py](../../tools/nonos_seal/release_set.py#L36 "nonos-capsules-dev")). Neither the development mirror nor the
development capsule set is in any release.

## Installing from it

In a development image, capsule_linux fetches the Alpine packages from
`10.0.2.2:8080`. That is the host, as the QEMU user network shows it to the
guest, and the guest asks with `dl-cdn.alpinelinux.org` as the Host line.
The fetch is dialled directly and logged as
`[LINUX] mirror 10.0.2.2 is on the local network: reached directly` ([raw.rs](../../userland/capsule_linux/src/linux/net/raw.rs#L31 "reached directly")).

The host serves it with `tools/nonos-mirror-relay`
([host tools](host-tools-boot.md#serve-package-mirrors-to-a-guest)), started before the boot:

    nix develop --command python3 tools/nonos-mirror-relay --cache target/mirror-cache

The relay fetches over HTTPS through the host proxy. A package the market
catalogue lists is served only as the bytes its lock pins
(`linux-catalogue.lock.json`, `B`), or not at all. The guest still checks
the Alpine signature and the pin of the market itself.

`--tamper APP` serves that app package with one byte changed, so a boot
shows the guest refusing bytes its pin does not name.

The Debian archive (`linux_debian`, for Kali) is dialled at the same relay in
a development build, and asked with the name of the archive itself, `kali.download`,
as the Host line (`dialled`, [install/mirror.rs](../../userland/capsule_linux/src/linux/install/mirror.rs#L60 "dialled"); `source`,
[install/deb/source.rs](../../userland/capsule_linux/src/linux/install/deb/source.rs#L41 "source")), so a Debian-family listing such as SimpleX installs
from it too. The guest still checks the signed index of the archive against the
pinned Kali key and each package against its SHA-256.
The Debian packages that the content of a listing pins are asked first of the
dated archive of Kali, `old.kali.org`, under the same root, and of `kali.download`
only when it lacks one, since `kali.download` keeps only the files its index names now
(`kept`, [install/deb/source.rs](../../userland/capsule_linux/src/linux/install/deb/source.rs#L53 "kept"); `first`,
[install/deb/pools.rs](../../userland/capsule_linux/src/linux/install/deb/pools.rs#L26 "first")). The relay relays both.

`--content DIR` also serves the NONOS package mirror that a development
image built with `linux_packages = "10.0.2.2:8080"` fetches its
`linux.nonos-*` listings from. `tools/nonos-dev-image` sets that in its copy
whenever the mirror is on (not `--offline`), and prints the relay line that
serves the `packages` folder of the seal. The installer asks with the
name of the mirror itself, `10.0.2.2`, as the Host line (`install/tools_install.rs`), and the
relay answers `/linux/<blake3>.tar` from DIR only when the BLAKE3 of the file is
its name, else 502 (`tools/nonos_mirror_relay/content.py`, [answer](../../tools/nonos_mirror_relay/content.py#L31 "answer")). DIR is the
`--package-out` of the generator. No release profile sets `linux_packages`.
