# Market: app images and the Linux catalogue

The records behind the Linux apps the Marketplace lists: how an app image is built and pinned by
one measurement, how the catalogue apps were to be booted to measure their boxes, the licence and
trademark record of their logos, and the screenshots of the runs. An app image entry is unsigned;
the release seal signs it and lists it, so the market index is never edited by hand
([app images](app-images.md)).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    alpine[Alpine closure] -->|members| pack[nonos_linux_pack image]
    pack -->|BLAKE3 of chunk list| entry[Image entry, unsigned]
    logs[Boot logs per app] -->|verdict --write| recipe[Catalogue recipe]
    logos[Logo record] -->|CLEAR or decided| recipe
    entry -->|signed and listed| seal[Release seal]
    recipe -->|signed and listed| seal
    seal -->|index| market[Marketplace capsule]
    logs -->|FAIL| refused[Left out of the release]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class market ring3
    class seal trusted
    class refused refused
```

## How it works

- **An app image.** An app and its Alpine closure are cut into members and listed by one
  measurement, the BLAKE3 root of its chunk list
  ([`image_build.py:94`](../../tools/nonos_linux_pack/image_build.py#L94 "measurement")). The entry
  under `nonos-data/market/images/` has the format `nonos.app-image-entry.v1`
  ([`image_entry.py:23`](../../tools/nonos_linux_pack/image_entry.py#L23 "FORMAT")) and holds no
  signature. The tree holds eight entries, among them go, gcc, rust, python3, nodejs and
  LibreOffice ([go](../../nonos-data/market/images/linux.nonos-image-go.json)).
- **Size.** The device takes an image of at most 1 GiB
  ([`format.rs:38`](../../userland/nonos_app_image/src/format.rs#L38 "MAX_IMAGE")); the pack tool
  cuts 4 MiB chunks by default
  ([`image_cli.py:31`](../../tools/nonos_linux_pack/image_cli.py#L31 "CHUNK")).
- **The catalogue.** The recipes are in
  [`linux-catalogue.json`](../../userland/capsule_market/linux-catalogue.json#L1 "nonos.linux-catalogue.v1").
  Each release names the box it installs in
  ([`catalogue.py:30`](../../tools/nonos_market_catalogue/catalogue.py#L30 "NOTE")); how a listing
  carries its box is on [the catalogue page](../userland/marketplace-catalogue.md).
- **Measured boxes.** The boot plan turns one serial log per app into a PASS or FAIL; `--write`
  puts the measured set of each passing app into its recipe
  ([`verdict.py:66`](../../tools/nonos_market_catalogue/verdict.py#L66 "PASS")). An app that fails
  stays out of the release ([boot plan](catalogue-boot-plan.md)).
- **Logos.** A recipe may name a logo only when its licence row starts with CLEAR, or is UNCLEAR
  with the release decision of 2026-10-25 written beside it
  ([`may_show`](../../tools/nonos_market_catalogue/logos.py#L55 "may_show")).

## Pages

| Page | What it holds |
|---|---|
| [App images](app-images.md) | when the pin moves, the build command, the size bound, files larger than a pack, publishing, the LibreOffice re-pins of 2026-11-05, toolchain images |
| [Catalogue boot plan](catalogue-boot-plan.md) | the 0.9.3 plan for 17 catalogue apps: the image, one boot and one log per app, three checks that must fail closed, the verdict and the release step |
| [The mirror on GitHub Pages](mirror-pages.md) | what a device asks the mirror for, the seventeen sites and their limits, the folder to push, the owner's push commands |
| [Logo licences](logos-licences.md) | one row per recipe, checked 2026-10-25, the clauses read, the release decisions, what the catalogue ships |
| [Evidence](evidence/) | screenshots of runs of 2026-10-25 and 2026-10-26 (keyring addresses, the meter on two profiles, the TPM probe, the development catalogue on the devnet) and a profanity install through the development mirror |

Related: how a person builds and lists an app and sells it for NOX, [the Agora](../userland/agora/);
how a curated Linux app becomes a listing with its own box,
[the marketplace catalogue](../userland/marketplace-catalogue.md).

## Interfaces

| File or command | What it is |
|---|---|
| `nonos-data/market/images/linux.nonos-image-<name>.json` | one unsigned image entry per app image |
| `userland/capsule_market/linux-catalogue.json` | the catalogue recipes, with their logos |
| `python3 -m nonos_linux_pack image ...`, from `tools` | builds an image, its chunk list and its entry ([app images](app-images.md)) |
| `PYTHONPATH=tools python3 -m nonos_market_catalogue.verdict [--write] app=log ...` | the verdict of each app from its logs ([boot plan](catalogue-boot-plan.md)) |

## Limits

- The boot plan names a debug build sealed with a throwaway key; re-signing with the real key
  belongs to the project, offline ([boot plan](catalogue-boot-plan.md)).
- The box of a catalogue app is kept by path: its dependencies, a copied ELF and the loader run
  in the default box ([catalogue](../userland/marketplace-catalogue.md)).
- The source of one logo (lame) could not be read; its row stays unconfirmed
  ([logo licences](logos-licences.md)).
- The logo record covers the 18 recipes of 2026-10-25. The recipe file now lists 31 apps; the 13
  others, from monero on ([`linux-catalogue.json:51`](../../userland/capsule_market/linux-catalogue.json#L51 "monero")), have no row there, and none of their recipes names a logo.

## Check it yourself

In the dev shell, so `b3sum` is on the PATH:

```
cd tools && python3 -m unittest nonos_market_catalogue.test_image_index nonos_market_catalogue.test_image_listing
cd tools && python3 -m unittest nonos_market_catalogue.test_logos nonos_market_catalogue.test_verdict
```

Every booted market run, by date, with its screenshots: [market evidence](evidence/README.md).
