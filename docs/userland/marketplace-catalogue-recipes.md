# The marketplace catalogue: recipes, generation and the lock

The recipes file, the arguments and extra packages a listing may name, how listings are generated, and the lock; part of [The marketplace catalogue](marketplace-catalogue.md).

## The recipes file

`userland/capsule_market/linux-catalogue.json` is versioned. Its shape is `{"format": "nonos.linux-catalogue.v1", "apps": [...]}`, and a file of any other format, shape, encoding, or more than 1 MiB is refused whole ([`tools/nonos_market_catalogue/recipes_file.py:31`](../../tools/nonos_market_catalogue/recipes_file.py#L31 "load"), `load`). Each app is an object of strings, and `args` and `with` lists of them:

| Key | Required | What it holds |
|---|---|---|
| `package` | yes | the Alpine package name |
| `licence` | yes | the licence expression the index must still give, exactly |
| `mask` | yes | the services, from WAYLAND NET_ANON NET_LISTEN_LO FILES_HOME MODELS_RO EXEC JIT TTY |
| `name`, `text` | yes | what the store shows |
| `calls` | no | the measured set, as `nonos-linux-pack syscalls --from-log` prints it |
| `dests` | no | a file inside the tree of the plan destinations, one a line; needs NET_ANON |
| `program` | no | the program the listing sells, as `usr/bin/<name>`, for a package of many programs |
| `args` | no | the long options the program starts with, before the person (below) |
| `with` | no | Alpine packages the install adds to the closure, which nothing the package needs names (below) |

Without `calls` the set is UNMEASURED: buckets 0 to 511 set and 512 clear ([`tools/nonos_market_catalogue/recipes.py:35`](../../tools/nonos_market_catalogue/recipes.py#L35 "UNMEASURED")). That is the market-ready form of "no set yet". A recipe is refused if:

- its licence is off the allowlist ([`tools/nonos_market_catalogue/licences.py:26`](../../tools/nonos_market_catalogue/licences.py#L26 "ALLOWED"));
- it names an unknown service;
- its set is not market ready;
- it is listed twice.

## Listed arguments

A recipe `args` are the words its program starts with, before the person: `monero` are `--daemon-address=<a public node>` and `--untrusted-daemon`. They are for a default that the program has no other way to take, not for anything the box grants: they add no service and no mask bit.

- **The rule.** 1 to 16 words, each `--name` or `--name=value`: a name of lowercase letters, digits and hyphens, a value of printable ASCII with no space, no option twice. The block they make is at most 1024 bytes. No shell reads them: each is one argv word as written (`tools/nonos_market_catalogue/listed_args.py`; the device copy of the rule is `userland/nonos_linux_policy/src/args/`, and both pin the same bytes).
- **Where they ride.** After the 256 policy bytes in the release `guest_policy`, as `"NLXARG01" | count | (length | word)...`. The publisher release signature and the index signature of the operator cover them with the policy. marketplace_abi bounds the field at 256 + 1024 bytes and refuses arguments after the policy of a vendor tier (`verdict/policy.rs`).
- **To the device.** The market hands them on after the policy and its keys (`OP_GET_LINUX_POLICY`, `nonos_market_proto::linux_policy`). init appends them to the install word `m` (`src/userspace/capsule_linux/install.rs`). The install role reads them whole before it fetches anything, refusing the install otherwise. It then writes them beside the program as `.nonos_linux_policy.args.bin`, before the policy, and vouches for them over the policy and the arguments together (`install/market/bind_args.rs`). An uninstall takes them out with the box (`take.rs`), and a package may not ship either name (`proof_names.rs`).
- **At start.** The personality reads them beside the program and holds them to that trailer and to the policy the program was bound to (`app/listed.rs`). It puts each one before the words of the person, except one whose option the person names themself, as `--name` or `--name=...` before any `--` (`app/args_listed.rs`). A file that is there but not vouched for refuses the start, and does not start the program without them. A program another program starts with `execve` gets only the words it is given.

*host-tested* (capsule_linux_proofs, market_proofs, market_proto, nonos_linux_policy, the catalogue suite). Not booted yet.

## Extra packages

A recipe `with` names Alpine packages its install adds to the closure: a plugin the program needs to be useful but no package depends on. zathura opens no PDF without `zathura-pdf-mupdf`, for one. They add no service and no mask bit. They install as dependencies do, so a program among them runs in the default box, those of not the listing.

- **The rule.** 1 to 8 names, each a package name by the rule of the generator (`names.py`, `PACKAGE`), none twice and not the recipe. Each must be in the fresh signed index, or the run stops by name (`tools/nonos_market_catalogue/listed_with.py`; the device copy of the rule is `userland/nonos_linux_policy/src/with/`, and both pin the same bytes).
- **The lock.** Each extra is pinned like the package of a recipe, by its index record version, checksum and size, but with no `B`, `G` or `R`, since no listing signs its `.apk`. An index that moves an extra stops the seal by name, and `--update-lock` pins a new one (`lock.py`, `lock_file.py`).
- **Where they ride.** In the same tail as the listed arguments, after them or straight after the policy, as `"NLXWITH1" | count | (length | name)...`. The publisher release signature and the index signature of the operator cover them. Arguments and extras together stay within the 1024 bytes of marketplace_abi after the policy. A listing with no `with` carries the bytes it always has.
- **To the device.** The market and init hand the tail on unchanged. The install role splits it where the arguments' own lengths end and reads both whole before it fetches anything, refusing the install otherwise (`install/market/tail.rs`). An extra is wanted after the listed package and its needs, and is resolved, verified by the checksum of the index and placed as any need is (`install/get/closure.rs`). The pin of the market holds the listed package alone. An uninstall takes the extras out with the closure. A tier, a tool or a Debian or pacman install refuses extras (`install/family.rs`).

*host-tested* (capsule_linux_proofs, market_proofs, nonos_linux_policy, the catalogue suite). No listing carries extras yet. Not booted.

## Generating listings

```sh
python3 tools/nonos-market-catalogue --out OUT.json --no-nonos \
  --operator-pubkey <64 hex> --catalogue userland/capsule_market/linux-catalogue.json \
  --serial N
```

For each recipe, the generator:

1. authenticates the package as [Catalogue authentication](marketplace-catalogue-authentication.md) says;
2. holds every index field to the spelling of Alpine (`tools/nonos_market_catalogue/names.py`);
3. checks the licence against the recipe;
4. writes the release.

Downloads are capped before they are read and written to the cache only whole (`fetch.py`). A failed download is tried again up to three times in all, after 2 and then 8 seconds, so one dropped connection does not stop a seal. A 4xx answer other than 408 or 429 is not tried again (`fetch.py`, `transient`). Each package is cached under the branch that served it, so a warm cache never names another branch in a release `package_url` (`sources.py`, `cached`).

Any fault stops the run with a message, so a seal lists every recipe or none. That covers a missing or malformed recipes file or lock, a bad publisher key, an index that fails its signature or has moved past the lock, and a package that fails any check. The cached copy of a failed package is dropped, so the next run fetches it again (`tools/nonos_market_catalogue/run.py`, `catalogue_run`). A recipe inside the namespace of another family (`kali.`, `blackarch.`, `qwen-`, `nonos-`) is refused. `python3 -m nonos_market_catalogue.documents OUT.json DIR`, run from `tools/`, splits the index into one unsigned document per listing, as committed under `nonos-data/market/catalogue/`. The publisher then signs each one with `marketplace-index sign-release`.

`mk/21-market.mk` and the seal (`tools/nonos_seal/market.py`) pass `--catalogue`, so the apps of the catalogue are in the signed baseline of 0.9.3: 31 recipes, 25 of them from Alpine and 6 built from source (SimpleX Chat and its core, and DarkFi app, darkfid, darkirc and drk), which list only with a package mirror. The maintainers chose that, and only the release holder signs it.

## The lock

`userland/capsule_market/linux-catalogue.lock.json` pins the version, checksum (`C:`) and size of the package each recipe resolved to, and the BLAKE3 of its whole `.apk` (`B`), which its listing signs. `C:` covers only the control and data members, so `B` is what keeps a same-size package with another signature member out. Its shape is `{"format": "nonos.linux-catalogue-lock.v3", "packages": {...}}`, and any other format, shape or encoding is refused whole (`tools/nonos_market_catalogue/lock.py`, `read`).

Every run fetches the signed indexes fresh, then holds them to the lock. A run stops, naming every package, if the index:

- resolves a recipe to another version or checksum;
- lacks the package of a recipe;
- has a recipe with no pin, or a pin with no recipe.

After the fetch, every listing `.apk` must be the one `B` pins. So two seals of one tree sign the same bytes or the second one stops. Alpine replaces the version of a package in place, so a security update stops the next seal by name. `--update-lock` writes the lock from a run instead of holding it to the lock. That is the deliberate step of a maintainer, and its diff is reviewed and committed like any other change.
