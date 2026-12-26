# nonos_dev

What `nonos dev` holds an app to when a person builds it on this machine: the
`app.manifest` in the app folder, which names the app, its language, what it
needs and what it may ask for, each capability in plain words read into the
capability bits the kernel grants. A needed capability is granted at start;
one it may ask for only when the person grants it at the console; anything the
manifest does not say whole is refused with its line and why
([`src/lib.rs:17`](src/lib.rs#L17 "nonos")). It is `no_std` and pure
([`Cargo.toml`](Cargo.toml)). `capsule_terminal` and `nonos_terminal_start`
use it, as do `nonos_dev_listing`, `nonos_dev_release_check` and several proof
crates. The user guide is [build an app](../../docs/using/build-an-app.md).

## What it holds

| Module | Role |
|---|---|
| [`manifest`](src/manifest.rs#L58 "parse") | the manifest, read whole or refused; at most 4096 bytes; `needs` must include `run` |
| [`words`](src/words.rs#L23 "CORE_EXEC") | each phrase a person reads and the kernel bits it stands for (`abi/caps.toml`) |
| [`refused`](src/refused.rs#L21 "Why") | why a manifest is refused, and on which line |
| [`lang`](src/lang.rs#L21 "Language") | the languages, each with its template and how its program is made |
| [`local`](src/local.rs#L31 "LOCAL_CEILING") | what a build tagged by this machine alone may hold: the kernel `LOCAL_CEILING` |
| [`build`](src/build.rs#L32 "SOURCES_MAX"), [`tar`](src/tar/mod.rs#L22 "fields") | the run `nonos dev build` starts in an `offline` Linux box, and the sources as a reproducible ustar stream |
| [`ask`](src/ask.rs#L46 "ask") | the manifest `nonos dev ask` writes: one phrase asked for at the console, every other line kept |
| [`check`](src/check.rs#L64 "check_build") | what `nonos dev build` decides before its run, from the bytes of the folder: the manifest, the ceiling, the language, the sources and the archive, each refusal the line the Terminal prints |
| [`kept`](src/kept.rs#L26 "NO_LOCAL_SIGN"), [`layout`](src/layout.rs#L26 "OUT") | whether a build is kept (start and ceiling tags both made), and the three files under `out/` |
| [`receipt`](src/receipt.rs#L31 "Made"), [`recipe`](src/recipe.rs#L34 "RECIPE_DOMAIN"), [`tree`](src/tree.rs#L25 "SEAL_DOMAIN") | the NRC v1 build receipt, the recipe digest, and the tree hashes it names |
| [`recipe_file`](src/recipe_file.rs#L38 "recipe_of") | the recipe digest as build writes it under `out/` and publish reads it back, nothing else reading |
| [`grant`](src/grant.rs#L38 "grantable") | the bits a phrase of `may ask for` stands for, and the line for each answer of `MkDevGrant` to `nonos dev grant` and `nonos dev confirm` |
| [`userland/nonos_dev/src/start.rs:25`](src/start.rs#L25 "ARGV_MAX") | the start blob `nonos dev run` hands the kernel, as nonos-std reads it |
| [`template`](src/template.rs#L59 "template"), [`scaffold`](src/scaffold.rs#L31 "scaffold") | the files of each template as the image carries them, and the folder `nonos dev new` writes, decided before a byte is written |
| [`templates/`](templates/README.md) | the folders `nonos dev new` copies: [rust](templates/rust/README.md), c, go, python |

## What its tests prove

| File | Property | Cite |
|---|---|---|
| `tests/manifest.rs` | a manifest reads into needed and asked bits; the whole file is refused for what it lacks | [manifest](tests/manifest.rs#L26 "a_manifest_reads_into_needed_and_asked_bits") |
| `tests/guide.rs` | the phrase table of the user guide is exactly the manifest words | [`userland/nonos_dev/tests/guide.rs:31`](tests/guide.rs#L31 "the_phrase_table_is_the_manifests_words") |
| `tests/local.rs` | the local ceiling is the kernel ceiling | [local](tests/local.rs#L26 "the_ceiling_is_the_kernels") |
| `tests/kept.rs`, `tests/release.rs` | without LocalSign nothing is kept and the line says why; a release Terminal neither tags nor starts | [kept](tests/kept.rs#L25 "without_local_sign_nothing_is_kept_and_the_line_says_why"), [release](tests/release.rs#L23 "a_release_terminal_neither_tags_nor_starts_and_says_why") |
| `tests/receipt.rs`, `tests/recipe.rs` | the receipt tree hash is the checker one; the recipe digest uses the chain domain | [receipt](tests/receipt.rs#L34 "the_tree_hash_is_the_checker_one"), [recipe](tests/recipe.rs#L33 "the_domain_and_the_longest_text_are_the_chains") |
| `tests/grant.rs` | only a phrase of `may ask for` is asked; every kernel answer, read from its source, has its own line; a full table is not said as a wrong code | [grant](tests/grant.rs#L73 "every_answer_to_a_request_has_its_own_line") |
| `tests/recipe_file.rs` | what build writes publish reads back to the same digest; a file changed by hand reads as nothing | [recipe_file](tests/recipe_file.rs#L24 "what_build_writes_publish_reads_back") |
| `tests/built_here.rs` | `nonos dev new` says a language is not built here exactly when `nonos dev build` would refuse it; Rust alone today | [built_here](tests/built_here.rs#L26 "new_says_a_language_is_not_built_exactly_when_build_would") |
| `tests/check.rs` | a template app passes with the archive, tree hash and recipe a build records; each refusal is its own line | [check](tests/check.rs#L51 "each_refusal_is_its_own_line") |
| `tests/ask.rs` | a needed phrase moves to `may ask for` and the rest of the file is kept; run, an unknown phrase or one asked already is refused | [ask](tests/ask.rs#L35 "a_needed_phrase_moves_to_may_ask_for_and_the_rest_is_kept") |
| `tests/tar.rs`, `tests/tar_system.rs` | ustar headers as a reader reads them; the system `tar`, when present, unpacks the same files | [tar](tests/tar.rs#L28 "headers_as_ustar_reads_them") |
| `tests/start.rs` | the start blob is byte for byte what nonos-std writes | [start](tests/start.rs#L22 "the_blob_nonos_std_writes") |
| `tests/templates.rs` | each template manifest reads and asks for nothing more | [templates](tests/templates.rs#L33 "each_template_manifest_reads_and_asks_for_nothing_more") |
| `tests/scaffold.rs` | each template carries every file of its folder; a new app has its name everywhere; a refused name, or one carrying a comment line, yields no file | [scaffold](tests/scaffold.rs#L47 "each_template_carries_every_file_of_its_folder") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --manifest-path userland/nonos_dev/Cargo.toml
```

## Limits

It decides and lays out bytes. The kernel makes the tags (`MkLocalSign`), the
Linux box runs the build, and the Terminal runs the commands. Only a
development seal grants LocalSign and ProcessSpawn
([`tests/release.rs`](tests/release.rs#L23 "a_release_terminal_neither_tags_nor_starts_and_says_why")).
