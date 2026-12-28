# The marketplace catalogue: apps built from source

How a recipe of kind `source` lists an app no distribution packages, from a build of its upstream or from the binary upstream publishes; part of [The marketplace catalogue](marketplace-catalogue.md).

## Apps built from source

Some apps are packaged by no distribution: DarkFi chat app and command-line tools, and SimpleX simplex-chat. A recipe of kind `source` lists one of these from a build of its upstream at a single commit, or from the binary its upstream publishes (below). [`nonos_market_catalogue/source_recipe.py:22`](../../tools/nonos_market_catalogue/source_recipe.py#L22 "checked") [`tools/nonos_market_catalogue/asset_recipe.py:39`](../../tools/nonos_market_catalogue/asset_recipe.py#L39 "is_asset") The chat app of DarkFi, `linux.nonos-darkfi-app`, is in the catalogue, built from v0.5.0, and drawn by the softpipe of mesa on the CPU. [`userland/capsule_market/linux-catalogue.json:96`](../../userland/capsule_market/linux-catalogue.json#L96 "darkfi-app") [`sources/darkfi-app-mesa.sh:8`](../../tools/nix/sources/darkfi-app-mesa.sh#L8 "softpipe") So is DarkIRC, `linux.nonos-darkfi-darkirc`, as darkirc and the IRC client sic in one box. [`capsule_market/linux-catalogue.json:64`](../../userland/capsule_market/linux-catalogue.json#L64 "darkfi-darkirc") [`sources/darkirc-box.sh:11`](../../tools/nix/sources/darkirc-box.sh#L11 "sic") So are its wallet, `linux.nonos-darkfi-drk`, a prompt over drk, and a local dev chain, `linux.nonos-darkfi-darkfid`: darkfid on localnet, minerd and drk in one box with no network. [`capsule_market/linux-catalogue.json:60`](../../userland/capsule_market/linux-catalogue.json#L60 "darkfi-drk") [`capsule_market/linux-catalogue.json:62`](../../userland/capsule_market/linux-catalogue.json#L62 "darkfi-darkfid") A testnet or mainnet node is not listed ([DarkFi](../using/darkfi.md)). The terminal client of SimpleX is in it as `linux.kali.nonos-simplex-chat`, from the v7.0.3 release binary of SimpleX. [`capsule_market/linux-catalogue.json:75`](../../userland/capsule_market/linux-catalogue.json#L75 "simplex-chat") The same binary is in it a second time as `linux.kali.nonos-simplex-core`, the engine NØNOS SimpleX window drives over its WebSocket API: its own package and program name (`usr/bin/simplex-core`), so its policy and listed arguments sit beside a program of their own, in the box FILES_HOME NET_ANON, with `--chat-server-port=5225 --yes-migrate`. [`userland/capsule_market/linux-catalogue.json:84`](../../userland/capsule_market/linux-catalogue.json#L84 "simplex-core")

| Key | Required | What it holds |
|---|---|---|
| `kind` | yes | `"source"` |
| `package` | yes | the name, of lower-case letters, digits, `-` and `.`, at most 58 long [`nonos_market_catalogue/source_recipe.py:41`](../../tools/nonos_market_catalogue/source_recipe.py#L41 "NAME") |
| `source` | yes | the git URL of the upstream: `https://`, a host by name and a path, with no user, port, query or fragment [`nonos_market_catalogue/source_recipe.py:18`](../../tools/nonos_market_catalogue/source_recipe.py#L18 "URL") |
| `commit` | yes | the full 40-hex commit it is built from [`nonos_market_catalogue/source_recipe.py:44`](../../tools/nonos_market_catalogue/source_recipe.py#L44 "COMMIT") |
| `build` | yes | the name of the nix recipe under `tools/nix/sources/` that builds it offline [`nonos_market_catalogue/source_recipe.py:45`](../../tools/nonos_market_catalogue/source_recipe.py#L45 "BUILD") |
| `program` | yes | the program the listing sells, as `usr/bin/<name>` |
| `licence`, `mask`, `name`, `text` | yes | as for an Alpine recipe [`nonos_market_catalogue/source_recipe.py:38`](../../tools/nonos_market_catalogue/source_recipe.py#L38 "NEEDED") |
| `calls`, `dests`, `logo`, `args`; `serve` | no | as for an Alpine recipe; `serve` is `name:port`, the one capsule (1 to 32 of `[a-z0-9._-]` from a letter) the kernel lets reach the one listener of the program on 127.0.0.1, at a port from 1 to 65535. It sets SERVE_ONE and writes a version 2 policy with the port and name at byte 217. [`nonos_linux_pack/serve.py:23`](../../tools/nonos_linux_pack/serve.py#L23 "AT_SERVE") It is refused with WAYLAND, named in `mask`, or in an Alpine recipe |

The rest of the recipe is checked as an Alpine one is: the allowlist, the services, the set, the dests file and the logo record. `index_licence` and `licence_source` describe an index, so a source recipe may not carry them. Its listing is `linux.nonos-<package>`. That is the namespace the device installs from the NONOS package mirror. [`install/tools.rs:31`](../../userland/capsule_linux/src/linux/install/tools.rs#L31 "PREFIX") [`nonos_market_catalogue/source_run.py:36`](../../tools/nonos_market_catalogue/source_run.py#L36 "PREFIX") The generator adds the prefix, so a recipe that names a reserved namespace itself (`nonos-`, `qwen-`, `kali.`, `blackarch.`) is refused.

**Content.** The generator builds nothing. The seal passes the output of the build as `--sources DIR`. DIR holds `<package>/`, a tree, or `<package>.tar`, a tar, but never both. Either one is bundled again by `packages.py` `bundle`: in path order, with no times and no owners. So the order of a tar and times never reach the listing. [`nonos_market_catalogue/source_content.py:18`](../../tools/nonos_market_catalogue/source_content.py#L18 "bundled") [`nonos_market_catalogue/packages.py:59`](../../tools/nonos_market_catalogue/packages.py#L59 "bundle") The content may hold only regular files, so a link, a hard link, a device, a path out of the tar, or an empty content is refused. [`nonos_market_catalogue/source_content.py:36`](../../tools/nonos_market_catalogue/source_content.py#L36 "regular")

**The listing.** For each source recipe the generator: [`nonos_market_catalogue/source_run.py:67`](../../tools/nonos_market_catalogue/source_run.py#L67 "source_entries")

1. checks that the content makes one pack [`nonos_market_catalogue/pack_size.py:28`](../../tools/nonos_market_catalogue/pack_size.py#L28 "MAX_PACK");
2. finds the program by `choose.rs` rule under the name of the install, `nonos-<package>`. It must be an ELF at the path of the recipe, no larger than 256 MiB, and no earlier name under `usr/bin` may carry the same bytes [`nonos_market_catalogue/apk.py:24`](../../tools/nonos_market_catalogue/apk.py#L24 "MAX_IMAGE") [`market/choose.rs:45`](../../userland/capsule_linux/src/linux/install/market/choose.rs#L45 "choose_from");
3. writes the content to `--package-out` as `<blake3>.tar`, for the mirror;
4. writes the release, `nonos-<package>@<commit>`: [`nonos_market_catalogue/source_run.py:25`](../../tools/nonos_market_catalogue/source_run.py#L25 "one")
   - `package_url` is `http://<mirror>/linux/<blake3>.tar`, and `package_hash` is that BLAKE3;
   - its `guest_policy` is built as an Alpine listing is: the BLAKE3 of the program, the mask, the ids, the dests hash, and the set, UNMEASURED unless measured.

On the device, `install/tools_install.rs` fetches the content from `NONOS_PACKAGE_MIRROR` and holds it to the pin of the index before it is unpacked. [`install/tools_install.rs:37`](../../userland/capsule_linux/src/linux/install/tools_install.rs#L37 "NONOS_PACKAGE_MIRROR") `install/market/run.rs` then binds the policy to the program, as for any market listing. So the device needs no change for these apps.

**Making the content present.** Before the generator runs, the seal (and
`tools/nonos-dev-image`, for its copy) runs `tools/nonos-linux-sources`
(`tools/nonos_linux_sources/`), so a clean checkout seals with no hand step. [`tools/nonos_linux_sources/ensure.py:97`](../../tools/nonos_linux_sources/ensure.py#L97 "ensure")
For each source recipe whose `<package>.tar` is missing or off its pin, it
takes the first of these that holds the sources lock `B` and `S`:

- the cache, `~/.cache/nonos/linux-sources/<B>.tar` (or
  `$NONOS_LINUX_SOURCES_CACHE`), filled by every earlier run [`nonos_linux_sources/cache.py:19`](../../tools/nonos_linux_sources/cache.py#L19 "NONOS_LINUX_SOURCES_CACHE");
- the content branch `content/linux-sources` of the `origin` of the checkout, read
  with `git fetch` and `git show` alone [`nonos_linux_sources/store.py:27`](../../tools/nonos_linux_sources/store.py#L27 "BRANCH");
- for a recipe naming upstream release binary, upstream itself through
  `tools/nonos-source-asset`. [`nonos_linux_sources/asset.py:31`](../../tools/nonos_linux_sources/asset.py#L31 "TOOL")

Each is held to the pin before it is taken, by the same bundling the
generator applies. A tar off its pin is never taken, from anywhere: a
cached one is dropped. [`nonos_linux_sources/cache.py:41`](../../tools/nonos_linux_sources/cache.py#L41 "unlink") A package none of them gives stops the seal, naming
the package and how its content is built. Nothing is relaxed: a release
still requires every source recipe.

**No mirror, none listed.** Without `--package-mirror`, the source recipes are left out, and each is named on stderr. [`nonos_market_catalogue/source_run.py:77`](../../tools/nonos_market_catalogue/source_run.py#L77 "skip") They are not checked, and their lock is neither read nor written. The release `nonos.toml` names the mirror `mirror.nonos.software:80` and the content `target/linux-sources`, so the release image lists them [`nonos.toml:50`](../../nonos.toml#L50 "linux_packages") [`nonos.toml:57`](../../nonos.toml#L57 "linux_sources"); a tree whose `linux_packages` is empty lists none. With a mirror, every source recipe must be listed or the run stops and names it. That covers:

- no `--sources`;
- missing or doubled content;
- a link;
- no program at the path of the recipe;
- a program that is not an ELF, or is past 256 MiB;
- a pack past its bounds;
- the lock not holding.

**The sources lock.** `userland/capsule_market/linux-catalogue.sources.lock.json` sits beside the Alpine lock. Its shape is `{"format": "nonos.linux-catalogue-sources-lock.v1", "sources": {...}}`. [`nonos_market_catalogue/source_lock.py:30`](../../tools/nonos_market_catalogue/source_lock.py#L30 "FORMAT") Each package is pinned by:

- `commit`;
- `B`, the BLAKE3 of the bundled content tar, which its listing signs;
- `S`, the size of the tar;
- `G` and `R`, its logo BLAKE3s. [`nonos_market_catalogue/source_pins.py:24`](../../tools/nonos_market_catalogue/source_pins.py#L24 "PINNED")

A missing file pins nothing, and any other format, shape or encoding is refused whole. [`nonos_market_catalogue/source_lock.py:37`](../../tools/nonos_market_catalogue/source_lock.py#L37 "read") [`nonos_market_catalogue/source_lock.py:57`](../../tools/nonos_market_catalogue/source_lock.py#L57 "held") A run stops, naming the package and the field, when the content of a rebuild, its size, the commit of the recipe or a logo is not the one pinned. It also stops for a recipe with no pin, or a pin with no recipe. `--update-lock` writes the sources lock as well, but only on a run with a mirror. The design also pins the nix narHash of the source; that waits for `tools/nix/sources/`.

```sh
python3 tools/nonos-market-catalogue --out OUT.json --no-nonos --operator-pubkey <64 hex> \
  --catalogue userland/capsule_market/linux-catalogue.json --serial N \
  --package-mirror 10.0.2.2:8080 --package-out target/linux-packages --sources DIR
```

For a development boot, `tools/nonos-mirror-relay --content target/linux-packages` serves that directory as the mirror ([the development mirror](../build/dev-mirror.md)). A listing id may appear only once in an index, so a source recipe whose name an in-tree tool already has stops the generator.

### The release binary of upstream

A source recipe may list the binary its upstream publishes instead of a build. In place of `commit` and `build` it names: [`tools/nonos_market_catalogue/asset_recipe.py:31`](../../tools/nonos_market_catalogue/asset_recipe.py#L31 "OWN")

| Key | Required | What it holds |
|---|---|---|
| `asset` | yes | the https URL of the one release file |
| `sha256` | yes | its sha256, 64 lower-case hex digits |
| `sums` | yes | the checksum file of upstream, another file of the same release directory |
| `family` | no | `"debian"`: listed as `linux.kali.nonos-<package>`, which the kernel passes as `deb:nonos-<package>`, so it installs and runs in the tree of the Debian family; the name is then at most 53 long [`tools/nonos_market_catalogue/asset_recipe.py:36`](../../tools/nonos_market_catalogue/asset_recipe.py#L36 "LONGEST") |
| `needs` | with `family` | the Debian packages that give its shared libraries, space separated |
| `debs` | with `family` | the whole closure those needs bring, one line a package, `<name> <version> <pool file> <sha256>`; every need is among them [`nonos_market_catalogue/asset_debs.py:40`](../../tools/nonos_market_catalogue/asset_debs.py#L40 "checked") |
| `pool` | with `family` | the archive root that keeps every one of those files, a dated snapshot that stays available: `https://old.kali.org/kali`, where Kali's quarterly snapshots stay |

`source` stays required: it says whose binary it is. The release is `nonos-<package>@<tag>`, the release directory the URL of the asset is in.

**Getting the content.** `tools/nonos-source-asset RECIPE.json --package-out target/linux-packages` runs on a machine that reaches the release. It stops at the first fault, and nothing it fetches is run:

1. upstream checksum file and its `.asc` must verify under the release key pinned at `userland/capsule_market/keys/simplex-build.asc`, fingerprint `BBDF7BDAD1548B16836AF5B9D53BDFD153C366BA`. [`nonos_market_catalogue/asset_sums.py:20`](../../tools/nonos_market_catalogue/asset_sums.py#L20 "FINGERPRINT") [`nonos_market_catalogue/asset_sums.py:28`](../../tools/nonos_market_catalogue/asset_sums.py#L28 "KEY") The key is that of SimpleX; another upstream gets its own key beside it;
2. the sha256 that file gives the asset, and the downloaded bytes' sha256, must both be that of the recipe;
3. with a family, each .deb of `debs` is fetched from `pool` by its pool file and held to its pinned sha256, with no index read, so the content is the same on any later day; one missing or changed stops the run with its name and version [`nonos_market_catalogue/asset_debs.py:57`](../../tools/nonos_market_catalogue/asset_debs.py#L57 "fetched"). Every DT_NEEDED name and the interpreter of the binary must be a library one of those packages places [`nonos_market_catalogue/elf_needed.py:27`](../../tools/nonos_market_catalogue/elf_needed.py#L27 "needed");
4. it writes `target/linux-sources/<package>.tar`, which holds the program and, for a family, `usr/share/nonos-debs/<package>`: one line per closure package, `<name> <version> <pool file> <sha256>`. [`nonos_market_catalogue/asset_needs.py:26`](../../tools/nonos_market_catalogue/asset_needs.py#L26 "DIR") The seal takes that directory as `--sources`. With `--package-out` it also writes the bundled `<blake3>.tar` that `nonos-mirror-relay --content` serves, and it prints the lock row.

With `--learn`, the sha256 is taken from the signed file instead of the recipe, and the filled-in recipe is written beside the tar. [`tools/nonos-source-asset:115`](../../tools/nonos-source-asset#L115 "learn") With `--pin-debs SNAPSHOT`, the needs are resolved to their closure by the rule of the device (`deb_closure.py`) from that snapshot's index under `old.kali.org`, held to its Release, and each file is fetched from its pool; the recipe with `debs` and `pool` is written beside the tar. A snapshot's Release is signed only while it is Kali's `kali-last-snapshot`, and the run says whether it was, so pins learned from an older one are reviewed as the commit that adds them. [`nonos_market_catalogue/deb_closure.py:38`](../../tools/nonos_market_catalogue/deb_closure.py#L38 "closure")

`--package NAME` takes the recipe of that package from `linux-catalogue.json` in place of a file. [`tools/nonos-source-asset:190`](../../tools/nonos-source-asset#L190 "recipe_of") Each run says whether the sources lock pins the content it gave, and if not, what the lock pins and what the run gave. [`tools/nonos-source-asset:199`](../../tools/nonos-source-asset#L199 "locked") `--write-lock` writes that one row into the sources lock, the logo marks and every other pin as they were, and prints the `B` it replaced; it is a step for the maintainer, and its diff is reviewed before it is committed. [`nonos_market_catalogue/source_lock.py:73`](../../tools/nonos_market_catalogue/source_lock.py#L73 "moved")

**When Kali updates one of these packages.** The recipe does not move by itself: the content keeps the versions its `debs` names until a maintainer moves them, and so does every device that installs it. Moving one takes these steps:

1. once the update is in a quarterly snapshot, `tools/nonos-source-asset --package NAME --pin-debs SNAPSHOT` resolves the closure from it and writes the recipe with the new `debs` beside the tar; that recipe goes into `linux-catalogue.json`;
2. `tools/nonos-source-asset --package NAME --write-lock` makes the new content, holds every .deb to its new pin, and pins its `B` and `S`;
3. the next seal signs the listing with that `B`. A device that installs the listing after that takes the new packages.

An update that is not yet in a snapshot is on `kali.download` alone, for as long as the index of Kali names it. `debs` can name it there by hand, with `pool` `https://kali.download/kali`, and the device then fetches it from the mirror, since the dated archive lacks it; the next snapshot moves it to `old.kali.org` with step 1.

**The listing and its lock.** The generator holds the content as for any source recipe. It also refuses a program whose sha256 is not that of the recipe, and a content whose Debian pins are malformed, missing for a family, present without one, leave out a need, or are not the recipe's `debs`. [`nonos_market_catalogue/source_asset.py:19`](../../tools/nonos_market_catalogue/source_asset.py#L19 "row") The sources lock pins an asset by `asset`, `sha256`, `A` (the BLAKE3 of the program) and `sums`, in place of `commit`, beside `B`, `S`, `G` and `R`. [`nonos_market_catalogue/source_pins.py:25`](../../tools/nonos_market_catalogue/source_pins.py#L25 "ASSET") A run stops by name when any of them moves.

**On the device.** `install/tools_install.rs` holds the content to the pin of the market as before. Then `install/deb/needs.rs` reads the pins, by the same rules, before the program is placed. [`userland/capsule_linux/src/linux/install/deb/needs.rs:53`](../../userland/capsule_linux/src/linux/install/deb/needs.rs#L53 "pinned") [`deb/pinned.rs:18`](../../userland/capsule_linux/src/linux/install/deb/pinned.rs#L18 "asset_needs") Each package is fetched by its pool file from the dated archive of Kali, `old.kali.org`, which keeps the files of every quarterly snapshot, else from the Debian mirror [`deb/pools.rs:26`](../../userland/capsule_linux/src/linux/install/deb/pools.rs#L26 "first"), held to its pinned SHA-256, and placed as a package of its own. The pins are part of the BLAKE3-pinned content, so no Debian index is read for them. Pins in a family other than Debian are refused. The pins name files of the recipe's dated pool; a device whose Debian mirror is Kali's rolling archive fails by name once Kali moves a pinned version out of its pool, and one whose mirror is `old.kali.org/kali` finds them there.

**When the mirror lacks it.** A content tar or an image whose file the mirror answers 404 or 410 for is not a failed download: the installer exits with its own reason, and the Marketplace and the Terminal say "The NØNOS mirror does not have this app yet. Nothing is wrong with this machine; try again later", muted and with no Retry. [`install/tools_install.rs:45`](../../userland/capsule_linux/src/linux/install/tools_install.rs#L45 "gone::was") [`image/run.rs:49`](../../userland/capsule_linux/src/linux/install/image/run.rs#L49 "gone::was") [`reason/package.rs:94`](../../userland/market_proto/src/reason/package.rs#L94 "WHY_NOT_ON_MIRROR") Any other failure, a broken stream or a refused request, stays "A package did not download, or did not verify", with Retry.

**When it is not on this machine yet.** An image whose chunk list this machine does not keep and its install medium does not carry comes over the network once. With no route up, or no answer, the install says "It is not on this machine yet, and it comes over the network once; connect, then try again", with Retry, rather than a download that broke. On a stick that carries the languages of the Terminal, and on a disk installed from one with its tools partition, the image is taken from the medium and no network is asked. [`image/local.rs`](../../userland/capsule_linux/src/linux/install/image/local.rs "absent") [`image/run.rs`](../../userland/capsule_linux/src/linux/install/image/run.rs "not_here_yet") [`reason/package.rs`](../../userland/market_proto/src/reason/package.rs "WHY_NOT_HERE_YET")
