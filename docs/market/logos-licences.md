# Linux app logos: licence and trademark record

Date checked: 2026-10-25. The record that the checks of logos-design.md read. One
row per app in userland/capsule_market/linux-catalogue.json (18 recipes:
the 17 in the 0.9.3 set plus profanity). The verdicts are read by
[logos.py](../../tools/nonos_market_catalogue/logos.py#L37 "RECORD").

The rule, verbatim: "Real logo where licence allows". A row is
CLEAR only when the licence of the logo itself AND the trademark terms of the project
explicitly permit showing it in a third-party store listing, including
the change NONOS makes (rasterise and resize). Silence counts as UNCLEAR.
An UNCLEAR or FORBIDDEN row gets a NONOS-drawn icon unless its verdict
carries a release decision ([decisions](logos-licences-decisions.md)). "No logo" rows get a NONOS-drawn icon
and need no decision.

Sources were read on the web only (GitHub pages, project
sites, two raw text files). Nothing was downloaded to the tree and no one
was contacted. Quotes are as the pages gave them on that date.

## Table

| App | Logo exists? (official source) | Licence the logo itself is under | Trademark / brand policy | Verdict |
|---|---|---|---|---|
| helix | Yes: logo.svg, logo_dark.svg, logo_light.svg at the root of github.com/helix-editor/helix. README: "Thanks to @jakenvac for designing the logo!" | No notice on the file. A collaborator (kirawi, 2024-06-14, accepted answer in discussion #10958): "It is licensed under the MPL 2.0 license". Repo licence MPL-2.0. | None found. MPL-2.0 s2.3 withholds logo rights (quoted below). | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| micro | Yes: assets/micro-logo.svg, micro-logo-mark.svg, micro-logo-drop.svg in github.com/micro-editor/micro (README shows micro-logo-drop.svg) | No notice on the files. Repo LICENSE is MIT for "this software and associated documentation files"; it does not say it covers artwork. | None found. | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| kakoune | Yes: doc/kakoune_logo.svg in github.com/mawww/kakoune; README: "Thanks to p0nce for designing the Kakoune logo." Also kakoune.org/img/kakoune_logo_32.png | No notice on the file. Repo is under UNLICENSE (public-domain dedication for "this software"). It does not say whether the logo, made by a third party, is dedicated too. | None found. | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| vim | Yes: runtime/vimlogo.svg (and .eps .pdf .gif .xpm .cdr) and runtime/vim16x16, vim32x32, vim48x48 (.png .gif .xpm) in github.com/vim/vim. vim.org/logos.php: "The official logo is the word "Vim" over a green diamond." | No notice on the files. They ship inside Vim, so the Vim licence applies (runtime/doc/uganda.txt). Copying unmodified parts is allowed with the licence text. Resizing makes a "modified" part, which triggers conditions II 1-2. | None found. vim.org/logos.php gives no terms. | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| bat | Yes: doc/logo-header.svg in github.com/sharkdp/bat | No notice on the file. Repo is MIT OR Apache-2.0 at the option of the user. Neither says it covers artwork. Apache-2.0 s6 withholds trademark rights. | None found. | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| eza | No logo found. The README shows a screenshot (docs/images/screenshots.png) and the org has an avatar. REUSE.toml names no image file. | n/a | None found. | NO LOGO (NONOS-drawn) |
| nnn | Yes: misc/logo/logo.svg, logo-64x64.png, logo-128x128.png in github.com/jarun/nnn | No notice in misc/logo/. Repo licence BSD-2-Clause; it does not say it covers artwork. | None found. | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| ncdu | No logo found. dev.yorhel.nl/ncdu shows only a decorative /img/scissors.png, which it does not call a logo. | n/a (the software is MIT) | None found. | NO LOGO (NONOS-drawn) |
| fzf | Yes: junegunn.github.io/fzf shows /android-chrome-192x192.png with alt "Logo". The README header is raw.githubusercontent.com/junegunn/i/master/fzf-color.png, which is not labelled a logo. | No notice. The site footer says "Copyright © 2025 Junegunn Choi". Repo licence MIT; it does not say it covers artwork. | None found. | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| git | Yes: git-scm.com/community/logos (git-scm.com/downloads/logos redirects there) | Stated on that page: "Git Logo by Jason Long is licensed under the Creative Commons Attribution 3.0 Unported License." | git-scm.com/about/trademark (Software Freedom Conservancy). The logos are "Marks" under s1. s2.2 allows use without written permission "To refer to the Git software in substantially unmodified form" and "To identify the Git software as a distinct component of a software offering". | CLEAR, with conditions (below) |
| tig | No logo found in github.com/jonas/tig (README has badges only; the visible listing has no image files) | n/a (GPL-2.0) | None found. | NO LOGO (NONOS-drawn) |
| lazygit | No logo identified. The header image of the README (user-images.githubusercontent.com/8456633/174470852-....png) has no alt text and is not called a logo. Other images are sponsor and Discord marks. | n/a. If the header image is a logo, nothing states its terms. Repo licence MIT. | None found. | NO LOGO (NONOS-drawn) |
| age | Yes: logo/logo.svg, logo.png, logo_white.svg, logo_white.png in github.com/FiloSottile/age | logo/README.md: "Copyright 2021 Filippo Valsorda". Permission only for unaltered use, revocable (quoted below). Designed by Studiovagante. | The logo README is the brand terms. Repo licence BSD-3-Clause has a no-endorsement clause. | UNCLEAR (FORBIDDEN for any altered form); release decision 2026-10-25: "Use them anyway", but only unaltered: no tile can show logo.png at its 1246x592 pixels, so age keeps its NONOS-drawn icon |
| minisign | No logo found (README has two badges only; jedisct1.github.io/minisign has no image) | n/a (ISC) | None found. | NO LOGO (NONOS-drawn) |
| flac | Yes: xiph.org/flac shows /flac/images/logo130.gif (alt "FLAC Logo"). Older copies are under doc/html/images/ in the FLAC source (gitlab.xiph.org). wiki.xiph.org/Logos lists FLAC logos (503 when checked, so its terms were not read). | No notice on the image. The FLAC README splits the licence: libraries Xiph BSD-like, programs GPL, "documentation is licensed under the GNU Free Documentation License". It does not say whether images under doc/ count as documentation. | No formal policy found. xiph.org/about: "The Xiph Fish Logo and the Vorbis.com many-fish logos are trademarks (™) of Xiph.Org." It does not name the FLAC logo. Informal 2003 list posts (not official) say logo use "currently needs permission". | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| lame | Probably: the LAME docs and site use images/logo.gif (alt "LAME Official Logo", 358x231, per mirrored doc/html). lame.sourceforge.io returned 403, so this was not confirmed at the source. | Unknown: no notice found. The software is LGPL. | None found. | UNCLEAR; release decision 2026-10-25: "Use them anyway" |
| geth | No Geth logo found. The github.com/ethereum/go-ethereum README has none, and geth.ethereum.org shows "go-ethereum" as plain text. An old gh-pages site had a mascot.png, which is not a current mark. The Ethereum diamond belongs to the Ethereum brand, not Geth. | n/a | ethereum.org/en/terms-of-use: Foundation marks "You must not use such marks without the prior written permission of the Foundation"; site content is CC BY 4.0 "Unless otherwise marked". Not applicable without a Geth logo; NONOS does not put the diamond in its place. | NO LOGO (NONOS-drawn) |
| profanity | Yes: icons/proIcon.png in its 0.14.0 source tree. The master icons/ of today lists profanity.svg, profanity-msg-bubble.png and profanity-new-message.png (seen 2026-10-25, no notice there). | GPL-3.0-or-later covers the 0.14.0 tree (not re-read on 2026-10-25). It does not say it covers artwork. | None found in the 0.14.0 tree. | UNCLEAR; release decision 2026-10-25: "Use them anyway" |

Count: CLEAR 1 (git). UNCLEAR 11 (helix, micro, kakoune, vim, bat, nnn,
fzf, age, flac, lame, profanity). No logo 6 (eza, ncdu, tig, lazygit,
minisign, geth). FORBIDDEN: none as a whole, but age forbids every altered
form.

## Parts

- [Clauses, per row](logos-licences-clauses.md)
- [Side findings, the release decisions, and what the catalogue ships](logos-licences-decisions.md)
