# capsule_app_store

`app_store` is the marketplace window, titled "NØNOS Marketplace". It shows the catalogue the
market capsule serves on `market.index`, filtered into NONOS, Linux and Community tabs, and for the
selected listing shows its publisher, release, and each install gate as a sentence, passing or
failing. It is for a desktop user browsing what can be installed. It holds no install or payment
logic of its own: it displays the answers of the market and asks the kernel to queue an install.
A release that names `this machine` as its validator (a local listing of a developer key the
person trusted) reads `Published and signed on this machine` on the catalogue gate and `You
trusted this developer key on this machine` on the validation gate, not the operator sentences.
The card of every `community.` listing has a `Developer key` row: BLAKE3-256 of the signing key
in 64 lowercase hex digits, in groups of four (`src/store/developer_key.rs`), the id the trust
prompt names.
When that release is vouched for, the card adds `Built on this machine`: a `Recipe` row and a
`Start tag` row, proof anchors 0 and 1 of the release as `OP_GET_RELEASE` now carries them, in the
same groups of four, and the sentence that the kernel checks the start tag at every start
(`src/store/built_here.rs`); an anchor absent or zero has no row.
A release that names proof anchors gets one line on whether bonded machines rebuilt these exact
bytes elsewhere, as `reproduced(anchor, package hash)` on NoxReleaseRegistry says through
`OP_GET_REBUILT`: rebuilt, not rebuilt, not read yet, or withdrawn when a jury refuted its claim,
asked again while unread (`src/store/rebuilt.rs`). A withdrawn release is not installed: the
market answers `INSTALL_READY` not ready for it, on the path the kernel asks.
`t` on a listing vouched for asks the shell to raise the prompt that stops trusting its developer
key (`OP_ASK_UNTRUST_KEY`, `src/store/trust_send.rs`), to rotate a key or one that was lost.

## Role

A `no_std` application on `nonos_app_skeleton` (`src/main.rs` calls `nonos_app_skeleton::run`
with `store::Store::new`). The kernel embeds it under `nonos-capsule-app-store` through the mirror
at `src/userspace/capsule_app_store/`. That feature is in `microkernel-desktop-base`, so the
standard desktop images carry the window and the offline desktop does not. The page is
[docs/using/marketplace.md](../../docs/using/marketplace.md).

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x40001819`, commented in `Capsule.mk` as
`CoreExec|IPC|Memory|GraphicsDisplayQuery|GraphicsSurfaceCreate|AppInstall`:

- `0x00000001` CoreExec and `0x00000010` Memory: run, and hold the catalogue (replies up to 96 KiB,
  `src/store/market/wire.rs`).
- `0x00000008` IPC: `market.index`, `app.terminal` and the window services.
- `0x00000800` GraphicsDisplayQuery and `0x00001000` GraphicsSurfaceCreate: its window surface.
- `0x40000000` AppInstall: the `mk_app_install`, `mk_app_install_status` and `mk_app_launch` calls
  in `src/store/install.rs` and `src/store/poll.rs`. The `Capsule.mk` comment states this asks for
  an install and does not perform one; it holds neither ForeignExec nor any store authority.

Endpoints: service `service:4940:app.store`, reply `reply:4941:endpoint.app.store.reply`.

## Interface

It serves no IPC requests; the one frame it reads on its service is the Terminal answer below. As a client of `market.index` (magic `0x4E4D4B54`, version 1, 1500 ms
timeout, `src/store/market/wire.rs`) it uses:

| Op | File | Purpose |
|---|---|---|
| 2 | `src/store/market/list.rs` | list every listing: id, measurement, name, ready flag |
| 3 | `src/store/market/detail.rs` | publisher and description |
| 4 | `src/store/market/release.rs` | default release version and operator note |
| 5 | `src/store/market/ready.rs` | verdict, eleven gate bits and the bond code |

No market call is made on a key or a click, nor before the first frame: the catalogue is asked
on the first tick, and `src/store/fill.rs` asks ops 3 to 5 one listing a tick, the selected one
first, then each description in turn so the search can match it. Each answer is kept on its
listing (`Known` in `src/store/listing.rs`) until `r` reloads; a market that stops answering is
not asked again until then. Every reply is checked by `nonos_market_proto` (magic, version, op and
request id), so an answer to an earlier call is never read as that of this one. After an install
is asked for, the window polls `mk_app_install_status` and says what happened in words
(`src/store/progress_text.rs`), wrapped to at most two lines of the detail pane. The words and
whether a retry could help come from `nonos_market_proto::reason`, which the Terminal `market`
reads too. Codes 10 to 20 are the reasons the model of a Qwen tier could not be fetched: no data
volume (no NONOS disk at all, no retry), a locked volume, no network, no signed model catalogue listing it,
a SHA-256 mismatch, a download cut short, no room, another download running, file names too long
for the volume, a machine with less memory than the tier needs, or a volume that could not be
reached (EIO or EAGAIN, a retry); 16 no room and 25 too little memory say that a live session holds
its volume in memory, and only the first offers a retry. An installed listing says where it is
held (`installed_line`): a package until restart, the tier of a model in memory on a live session.
A reason no retry can change shows Live boot or Details on the
button, never Retry. The card of a Qwen tier says what installing it downloads and the memory it
needs (`src/store/model_card.rs`): the pins' summed length, which `build.rs` reads from the
personality pin tables, and the memory rule of the model fetcher, `capsule_model_fetch/src/need.rs`,
mounted by `#[path]`. Keys
(`src/store/event_keys.rs`, `src/store/event_actions.rs`): arrows, Page Up and Down, Home and End
move; Left and Right change tab; `/` opens search; Enter installs, waits or opens, and after an
uninstall that stopped asks to uninstall again; `o` opens; `u` (or Remove on an installed card)
uninstalls, and asks the system even for a listing this boot never installed, since a tier model
may be on the disk from an earlier boot (`src/store/next_step.rs`); `r` reloads. For an installed
Linux listing the pane asks once per store session whether to prove how it ran (I-B9a,
`src/store/proof.rs`): `y` asks the headless prover, `n` says not now or stops a run, `p` asks
again. Painting lives in `src/store/ui/`.

An app built on this machine (a `community.` listing whose release the market vouched for, with
every gate passed) is never installed: Enter sends `nonos_terminal_start::request` with the name
after `community.` to `app.terminal`, without waiting (`src/store/local_send.rs`). The Terminal
answers the store service; the skeleton hands that frame to `peer_frame`, and only the answer to
the request awaited, from the pid that owned `app.terminal` when it was sent, is read. Each answer
reads as a sentence in `src/store/local_start.rs`, which `market_proofs` mounts.

From build to run: `nonos dev build`, then `nonos dev publish` lists the app as `community.NAME`.
Enter on it while its release is not vouched for asks the desktop shell (`desktop_shell`,
OP_ASK_TRUST_KEY) to raise the trust prompt, with the listing key, its name cut to 64 printable
bytes and its id (`src/store/trust_send.rs`); the window says `the system asks you to trust its
developer key`, `another prompt is open: answer it, then press Enter`, or `the system did not
ask:` and why (`src/store/trust_ask.rs`, `trust_said.rs`). Trust in the prompt; the release is
read again every 5 seconds for two minutes, or on `r`, and once it reads as vouched for Enter
runs the app in the Terminal.

`w` on an app installed here opens a review under its reviews: left and right pick 1 to 5 stars,
typing adds up to 280 printable characters, Enter asks the shell (OP_ASK_REVIEW) to show it for a
click on Post, and Esc drops it (`src/store/draft.rs`, `review_send.rs`). The window never holds the
review key: the market signs what the shell hands it. Once the prompt is up the reviews are read
again every 5 seconds, for two minutes, until they show it (`fill_order.rs`).

## State and privacy

In memory only: the listings with the install progress of each one, the cursor, scroll, tab, search
text and the last answers from the market (`src/store/state.rs`), and a proof once made, wiped when
dropped and never sent. It reads no files, writes nothing,
and has no FileSystem or Network bit; it does not see package bytes or URLs (the release URL is
skipped in `src/store/market/release.rs`).

## Build and test

- `make nonos-mk-app_store` and `make nonos-mk-app_store-sign`.

`userland/model_fetch_proofs` mounts `src/store/progress.rs` and `progress_text.rs` and checks
that every model reason reads as its own sentence. `userland/market_proofs` tests the market capsule
readiness gate that this window displays, and mounts the search, the order the market is asked
in, the progress words and buttons, and what Enter and `u` do (`src/store/next_step.rs`).

## Not done yet

- Only `linux.` listings can be installed or opened (`src/store/install.rs`), and Community
  listings built on this machine started or their key trusted; NONOS listings, and Community
  listings whose release the market did not return, answer "part of this system: start it from
  the dock", though no image has a dock (`userland/capsule_desktop_shell/Capsule.mk:33-40`).
- `build.rs` exports `ABOUT_GIT_SHA`, but nothing in `src/` reads it.
