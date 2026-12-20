# The marketplace catalogue: apps built from source

How a recipe of kind `source` lists an app no distribution packages, from a build of its upstream or from the binary upstream publishes; part of [The marketplace catalogue](marketplace-catalogue.md).

## Apps built from source

Some apps are packaged by no distribution: DarkFi chat app and command-line tools, and SimpleX simplex-chat. A recipe of kind `source` lists one of these from a build of its upstream at a single commit, or from the binary its upstream publishes (below) (`tools/nonos_market_catalogue/source_recipe.py`, `checked`). The chat app of DarkFi, `linux.nonos-darkfi-app`, is in the catalogue, built from v0.5.0, and drawn by the softpipe of mesa on the CPU (tools/nix/sources/darkfi-app-*.sh). So is DarkIRC, `linux.nonos-darkfi-darkirc`, as darkirc and the IRC client sic in one box (tools/nix/sources/darkirc-box.sh). So are its wallet, `linux.nonos-darkfi-drk`, a prompt over drk, and a local dev chain, `linux.nonos-darkfi-darkfid`: darkfid on localnet, minerd and drk in one box with no network (tools/nix/sources/darkfi-wallet-box.sh). A testnet or mainnet node is not listed ([DarkFi](../using/darkfi.md)). The terminal client of SimpleX is in it as `linux.kali.nonos-simplex-chat`, from the v7 of SimpleX.0.3 release binary. The same binary is in it a second time as `linux.kali.nonos-simplex-core`, the engine NØNOS SimpleX window drives over its WebSocket API: its own package and program name (`usr/bin/simplex-core`), so its policy and listed arguments sit beside a program of their own, in the box FILES_HOME NET_ANON, with `--chat-server-port=5225 --yes-migrate`.

| Key | Required | What it holds |
|---|---|---|
| `kind` | yes | `"source"` |
| `package` | yes | the name, of lower-case letters, digits, `-` and `.`, at most 58 long |
| `source` | yes | the git URL of the upstream: `https://`, a host by name and a path, with no user, port, query or fragment |
| `commit` | yes | the full 40-hex commit it is built from |
| `build` | yes | the name of the nix recipe under `tools/nix/sources/` that builds it offline |
| `program` | yes | the program the listing sells, as `usr/bin/<name>` |
| `licence`, `mask`, `name`, `text` | yes | as for an Alpine recipe |
| `calls`, `dests`, `logo`, `args`; `serve` | no | as for an Alpine recipe; `serve` is `name:port`, the one capsule (1 to 32 of `[a-z0-9._-]` from a letter) the kernel lets reach the one listener of the program on 127.0.0.1, at a port from 1 to 65535. It sets SERVE_ONE and writes a version 2 policy with the port and name at byte 217 (`tools/nonos_linux_pack/serve.py`). It is refused with WAYLAND, named in `mask`, or in an Alpine recipe |

The rest of the recipe is checked as an Alpine one is: the allowlist, the services, the set, the dests file and the logo record. `index_licence` and `licence_source` describe an index, so a source recipe may not carry them. Its listing is `linux.nonos-<package>`. That is the namespace the device installs from the NONOS package mirror (`userland/capsule_linux/src/linux/install/tools.rs`). The generator adds the prefix, so a recipe that names a reserved namespace itself (`nonos-`, `qwen-`, `kali.`, `blackarch.`) is refused.

**Content.** The generator builds nothing. The seal passes the output of the build as `--sources DIR`. DIR holds `<package>/`, a tree, or `<package>.tar`, a tar, but never both. Either one is bundled again by `packages.py` `bundle`: in path order, with no times and no owners. So the order of a tar and times never reach the listing (`tools/nonos_market_catalogue/source_content.py`, `bundled`). The content may hold only regular files, so a link, a hard link, a device, a path out of the tar, or an empty content is refused.

**The listing.** For each source recipe the generator (`tools/nonos_market_catalogue/source_run.py`, `source_entries`):

1. checks that the content makes one pack (`pack_size.py`);
2. finds the program by `choose.rs` rule under the name of the install, `nonos-<package>`. It must be an ELF at the path of the recipe, no larger than 128 MiB (`apk.py`, `MAX_IMAGE`), and no earlier name under `usr/bin` may carry the same bytes;
3. writes the content to `--package-out` as `<blake3>.tar`, for the mirror;
4. writes the release, `nonos-<package>@<commit>`:
   - `package_url` is `http://<mirror>/linux/<blake3>.tar`, and `package_hash` is that BLAKE3;
   - its `guest_policy` is built as an Alpine listing is: the BLAKE3 of the program, the mask, the ids, the dests hash, and the set, UNMEASURED unless measured.

On the device, `install/tools_install.rs` fetches the content from `NONOS_PACKAGE_MIRROR` and holds it to the pin of the index before it is unpacked. `install/market/run.rs` then binds the policy to the program, as for any market listing. So the device needs no change for these apps.

**Making the content present.** Before the generator runs, the seal (and
`tools/nonos-dev-image`, for its copy) runs `tools/nonos-linux-sources`
(`tools/nonos_linux_sources/`), so a clean checkout seals with no hand step.
For each source recipe whose `<package>.tar` is missing or off its pin, it
takes the first of these that holds the sources lock `B` and `S`:

- the cache, `~/.cache/nonos/linux-sources/<B>.tar` (or
  `$NONOS_LINUX_SOURCES_CACHE`), filled by every earlier run;
- the content branch `content/linux-sources` of the `origin` of the checkout, read
  with `git fetch` and `git show` alone;
- for a recipe naming upstream release binary, upstream itself through
  `tools/nonos-source-asset`.

Each is held to the pin before it is taken, by the same bundling the
generator applies. A tar off its pin is never taken, from anywhere: a
cached one is dropped. A package none of them gives stops the seal, naming
the package and how its content is built. Nothing is relaxed: a release
still requires every source recipe.

**No mirror, none listed.** Without `--package-mirror`, the source recipes are left out, and each is named on stderr. They are not checked, and their lock is neither read nor written. The release `nonos.toml` names the mirror `mirror.nonos.software:80` and the content `target/linux-sources`, so the release image lists them; a tree whose `linux_packages` is empty lists none. With a mirror, every source recipe must be listed or the run stops and names it. That covers:

- no `--sources`;
- missing or doubled content;
- a link;
- no program at the path of the recipe;
- a program that is not an ELF, or is past 128 MiB;
- a pack past its bounds;
- the lock not holding.

**The sources lock.** `userland/capsule_market/linux-catalogue.sources.lock.json` sits beside the Alpine lock. Its shape is `{"format": "nonos.linux-catalogue-sources-lock.v1", "sources": {...}}`. Each package is pinned by:

- `commit`;
- `B`, the BLAKE3 of the bundled content tar, which its listing signs;
- `S`, the size of the tar;
- `G` and `R`, its logo BLAKE3s.

A missing file pins nothing, and any other format, shape or encoding is refused whole (`tools/nonos_market_catalogue/source_lock.py`, `read`). A run stops, naming the package and the field, when the content of a rebuild, its size, the commit of the recipe or a logo is not the one pinned. It also stops for a recipe with no pin, or a pin with no recipe. `--update-lock` writes the sources lock as well, but only on a run with a mirror. The design also pins the nix narHash of the source; that waits for `tools/nix/sources/`.

```sh
python3 tools/nonos-market-catalogue --out OUT.json --no-nonos --operator-pubkey <64 hex> \
  --catalogue userland/capsule_market/linux-catalogue.json --serial N \
  --package-mirror 10.0.2.2:8080 --package-out target/linux-packages --sources DIR
```

For a development boot, `tools/nonos-mirror-relay --content target/linux-packages` serves that directory as the mirror ([the development mirror](../build/dev-mirror.md)). A listing id may appear only once in an index, so a source recipe whose name an in-tree tool already has stops the generator.

### The release binary of upstream

A source recipe may list the binary its upstream publishes instead of a build (`tools/nonos_market_catalogue/asset_recipe.py`). In place of `commit` and `build` it names:

| Key | Required | What it holds |
|---|---|---|
| `asset` | yes | the https URL of the one release file |
| `sha256` | yes | its sha256, 64 lower-case hex digits |
| `sums` | yes | the checksum file of upstream, another file of the same release directory |
| `family` | no | `"debian"`: listed as `linux.kali.nonos-<package>`, which the kernel passes as `deb:nonos-<package>`, so it installs and runs in the tree of the Debian family; the name is then at most 53 long |
| `needs` | with `family` | the Debian packages that give its shared libraries, space separated |

`source` stays required: it says whose binary it is. The release is `nonos-<package>@<tag>`, the release directory the URL of the asset is in.

**Getting the content.** `tools/nonos-source-asset RECIPE.json --package-out target/linux-packages` runs on a machine that reaches the release. It stops at the first fault, and nothing it fetches is run:

1. upstream checksum file and its `.asc` must verify under the release key pinned at `userland/capsule_market/keys/simplex-build.asc`, fingerprint `BBDF7BDAD1548B16836AF5B9D53BDFD153C366BA` (`asset_sums.py`). The key is that of SimpleX; another upstream gets its own key beside it;
2. the sha256 that file gives the asset, and the downloaded bytes' sha256, must both be that of the recipe;
3. with a family, the index of Kali is verified under the pinned Kali key, as the catalogue verifies it. The needs are resolved to their closure by the rule of the device (`deb_closure.py`), and each .deb is held to the index. Every DT_NEEDED name and the interpreter of the binary must be a library one of those packages places (`elf_needed.py`, `deb_files.py`);
4. it writes `target/linux-sources/<package>.tar`, which holds the program and, for a family, `usr/share/nonos-debs/<package>`: one line per closure package, `<name> <version> <pool file> <sha256>` (`asset_needs.py`). The seal takes that directory as `--sources`. With `--package-out` it also writes the bundled `<blake3>.tar` that `nonos-mirror-relay --content` serves, and it prints the lock row.

With `--learn`, the sha256 is taken from the signed file instead of the recipe, and the filled-in recipe is written beside the tar.

**The listing and its lock.** The generator holds the content as for any source recipe. It also refuses a program whose sha256 is not that of the recipe, and a content whose Debian pins are malformed, missing for a family, present without one, or leave out a need (`source_asset.py`, `row`). The sources lock pins an asset by `asset`, `sha256`, `A` (the BLAKE3 of the program) and `sums`, in place of `commit`, beside `B`, `S`, `G` and `R` (`source_pins.py`). A run stops by name when any of them moves.

**On the device.** `install/tools_install.rs` holds the content to the pin of the market as before. Then `install/deb/needs.rs` reads the pins, by the same rules (`install/deb/pinned.rs`), before the program is placed. Each package is fetched from the Debian mirror by its pool file, held to its pinned SHA-256, and placed as a package of its own. The pins are part of the BLAKE3-pinned content, so no Debian index is read for them. Pins in a family other than Debian are refused. When Kali moves a pinned version out of its pool, the install fails by name until the recipe is pinned again.
