# Linux app logos: findings and decisions

This page covers findings that are not logo questions, the release decisions
of 2026-10-25, and what the catalogue ships.

## Side findings, not logo questions

- geth: the go-ethereum README says the binaries ("all code inside of the
  `cmd` directory") are GPL-3.0, and only the library is LGPL-3.0. The
  recipe now says GPL-3.0-or-later and keeps the Alpine field,
  LGPL-3.0-or-later, as its `index_licence` ([linux-catalogue.json](../../userland/capsule_market/linux-catalogue.json#L44 "index_licence")),
  which catalogue.py checks against the index ([catalogue.py](../../tools/nonos_market_catalogue/catalogue.py#L43 "index_licence")). So the
  licence of the listing names the licence of the binary.
- eza: upstream main is now EUPL-1.2 (README, REUSE.toml). The pinned
  0.18.16 is MIT, as the recipe says. A version bump would need the
  allowlist ([licences.py](../../tools/nonos_market_catalogue/licences.py#L26 "ALLOWED")) to accept EUPL-1.2.

## Release decisions, 2026-10-25

The decisions on the open rows, verbatim:

- The 11 UNCLEAR rows (helix, micro, kakoune, vim, bat, nnn, fzf, age, flac,
  lame, profanity): "Use them anyway". Each shows the real logo of its project.
- git: "Yes, with the conditions (Recommended)". The real logo, with the
  credit "Git Logo by Jason Long, CC BY 3.0", a ™ on first prominent
  mention, and no wording that implies association with the Git project.

How the catalogue carries out the first decision:

- The terms of age itself are the only explicit restriction found. They allow use
  "as long as they are unaltered, are not combined with other text or
  graphic", and the permission is revocable. So age shows logo/logo.png at
  its own pixels, alone. Where the store can only show a resized or tinted
  tile, age shows its NONOS-drawn icon instead.
- vim shows runtime/vim48x48.png unmodified, under its licence I, with the
  licence text reachable from the listing.
- Each of the 11 keeps the source and terms of its row here. If a project later
  objects or states terms, the row moves to FORBIDDEN and the app falls back
  to its NONOS-drawn icon at the next seal.
- The source of lame could not be reached (403). Its row stays unconfirmed until
  the logo file is read from the LAME source tree.

## What the catalogue ships, 2026-10-25 (catalogue/logos)

The Verdict cell is what tools/nonos_market_catalogue/logos.py reads ([verdicts](../../tools/nonos_market_catalogue/logos.py#L45 "verdicts")): a
recipe may name a logo only when the verdict of its row starts with CLEAR, or
starts with UNCLEAR and carries the first decision as logos.py spells it
(`release decision 2026-10-25: "Use them anyway"`, [RULING](../../tools/nonos_market_catalogue/logos.py#L40 "RULING")). Each vendored file is the upstream
file byte for byte, under userland/capsule_market/logos/, fetched from:

| App | File | Fetched from | Shown as |
|---|---|---|---|
| git | git.svg | https://git-scm.com/images/logos/downloads/Git-Icon-1788C.svg | resized to 36 px |
| helix | helix.svg | https://raw.githubusercontent.com/helix-editor/helix/24.03/logo.svg | resized to 36 px |
| micro | micro.svg | https://raw.githubusercontent.com/micro-editor/micro/v2.0.13/assets/micro-logo-mark.svg | resized to 36 px |
| kakoune | kakoune.svg | https://raw.githubusercontent.com/mawww/kakoune/v2024.05.18/doc/kakoune_logo.svg | resized to 36 px |
| vim | vim.png | https://raw.githubusercontent.com/vim/vim/v9.1.0707/runtime/vim48x48.png | its own 48x48 pixels, unmodified; vim-licence.txt (runtime/doc/uganda.txt at the same tag) beside it |
| bat | bat.svg | https://raw.githubusercontent.com/sharkdp/bat/v0.24.0/doc/logo-header.svg | resized to fit 36 px |
| nnn | nnn.svg | https://raw.githubusercontent.com/jarun/nnn/v4.9/misc/logo/logo.svg | resized to 36 px |
| fzf | fzf.png | https://junegunn.github.io/android-chrome-192x192.png (the page of the site links /android-chrome-192x192.png) | resized to 36 px |
| flac | flac.gif | https://xiph.org/flac/images/logo130.gif | resized to fit 36 px |
| lame | lame.gif | https://sourceforge.net/p/lame/svn/HEAD/tree/trunk/lame/doc/html/images/logo.gif?format=raw | resized to fit 36 px |
| profanity | profanity.png | https://raw.githubusercontent.com/profanity-im/profanity/0.14.0/icons/proIcon.png | its own 32x32 pixels |

- lame: the logo file was read from the LAME source tree (SVN trunk,
  doc/html/images/logo.gif, a 358x231 GIF, as the mirrored docs said), so
  the row is confirmed. lame.sourceforge.io still returned 403.
- age: no file is vendored. Its terms allow only unaltered use, and its
  logo.png is 1246x592, which no tile shows at its own pixels, so age keeps
  its NONOS-drawn icon, as the decision above says.
- No logo (eza, ncdu, tig, lazygit, minisign, geth) and age: the store
  draws a NONOS icon from the toolkit mask set, tinted, by kind.
- The credit of git ("Git Logo by Jason Long, CC BY 3.0"), the ™ and the vim
  licence text are recorded in [userland/capsule_market/logos/README.md](../../userland/capsule_market/logos/README.md#L17 "Jason");
  logos-design.md section 3 says where the store shows them.
