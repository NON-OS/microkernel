# capsule_game_2048

`game_2048` is a proof-of-concept app: the 2048 sliding tile game in a window, played with the
arrow keys. It is for anyone at the desktop who wants a small game, and it doubles as an example
of an upstream `no_std` crate driving a NONOS window. The header of its `Cargo.toml` says it ships
only through the on-disk package store
([`userland/capsule_game_2048/Cargo.toml:3-4`](Cargo.toml#L3-L4 "on-disk package store")).

## What it holds

| Crate | Use | Source |
|---|---|---|
| `tools-2048` 0.4.1, MIT, vendored under `userland/upstream-src/tools-2048` from github.com/amamic1803/tools-2048-rs | the rules: board, moves, score, game over | [`userland/capsule_game_2048/Cargo.toml:22`](Cargo.toml#L22 "tools-2048"), [`userland/upstream-src/tools-2048/Cargo.toml:3-9`](../upstream-src/tools-2048/Cargo.toml#L3-L9 "0.4.1") |
| `nonos_app_skeleton` | entry, window, event loop | [`userland/capsule_game_2048/Cargo.toml:20`](Cargo.toml#L20 "nonos_app_skeleton") |
| `nonos_toolkit` | theme roles, contrast floor, display scale | [`userland/capsule_game_2048/Cargo.toml:21`](Cargo.toml#L21 "nonos_toolkit") |

This capsule adds only input mapping, colours and painting; the upstream crate keeps its own
tests in `userland/upstream-src/tools-2048/tests`.

## What it does

1. `_start` calls `nonos_app_skeleton::run` with `Game2048::new`
   ([`userland/capsule_game_2048/src/main.rs:28-31`](src/main.rs#L28-L31 "Game2048::new")).
2. A new board is `Game::<4>::new_seeded` from `mk_time_millis`; a refused board exits with
   status 1
   ([`userland/capsule_game_2048/src/game/app.rs:26-31`](src/game/app.rs#L26-L31 "new_seeded")).
3. Only key-down events count. Left, Right, Up and Down become a `GameMove`; Esc closes; `R` or
   `r` (0x52, 0x72) starts a new board. Moves are ignored once the game is over, and the window
   repaints only when a move changed the board
   ([`userland/capsule_game_2048/src/game/event.rs:22-49`](src/game/event.rs#L22-L49 "GameMove")).
4. `paint` clears to the theme background, centres the 360 by 480 layout in whatever window it
   has, and draws the title, `SCORE` and the score, the 4 by 4 board in 66-pixel tiles on a
   76-pixel step, and `GAME OVER` on a band of the background
   ([`userland/capsule_game_2048/src/game/paint.rs:26-94`](src/game/paint.rs#L26-L94 "GAME OVER")).
5. Tile colours come from the theme: accent, warn, danger and ok each first as a light tint of the
   board and then solid, 512 and 1024 as blends, and 2048 or more in the text colour. The digits
   take the first of text, background, black or white that meets the body contrast floor
   ([`userland/capsule_game_2048/src/game/paint.rs:96-131`](src/game/paint.rs#L96-L131 "tile_ink")).

It serves no IPC requests of its own; its window and input traffic is what the skeleton carries
to the compositor, window manager and input router.

## Window

Title "2048", id `0x3230_3438`, content 360 by 480 pixels plus the frame `window_for` adds, at
(380, 120), input mask key down
([`userland/capsule_game_2048/src/game/manifest.rs:19-39`](src/game/manifest.rs#L19-L39 "window_for")).

## How a run is judged

A screenshot of a booted run on 25 October 2026 shows the window after `install game_2048` in the
Terminal: the title, `SCORE` 0 and a fresh board with one tile
([`docs/release-evidence/0.9.3/ksec-windows/game_2048_1080p.png`](../../docs/release-evidence/0.9.3/ksec-windows/game_2048_1080p.png),
[`docs/release-evidence/0.9.3/ksec-windows/README.md:1`](../../docs/release-evidence/0.9.3/ksec-windows/README.md#L1 "25 October 2026")).
A 1024 by 768 screenshot of the same run is beside it
([`docs/release-evidence/0.9.3/ksec-windows/README.md:7`](../../docs/release-evidence/0.9.3/ksec-windows/README.md#L7 "game_2048_1024x768.png")).

Host proofs in `demo_screen_proofs` mount the manifest, the decimal printer and the painter:

| Check | Source |
|---|---|
| the window keeps its whole content area on four display modes | [`userland/demo_screen_proofs/tests/screens/app_windows.rs:39`](../demo_screen_proofs/tests/screens/app_windows.rs#L39 "game_2048") |
| every digit reads on its tile, under every theme | [`userland/demo_screen_proofs/tests/screens/game_2048_palette.rs:82`](../demo_screen_proofs/tests/screens/game_2048_palette.rs#L82 "every_tiles_digits_read_on_it") |
| a tile is painted the colour the palette gives it | [`userland/demo_screen_proofs/tests/screens/game_2048_palette.rs:93`](../demo_screen_proofs/tests/screens/game_2048_palette.rs#L93 "a_tile_is_painted_in_the_colour_the_palette_gives_it") |
| the digits use their ink, and `GAME OVER` sits on the ground | [`userland/demo_screen_proofs/tests/screens/game_2048_palette.rs:101`](../demo_screen_proofs/tests/screens/game_2048_palette.rs#L101 "the_digits_are_drawn_in_their_tiles_ink_and_game_over_on_the_ground") |

`kernel_proofs` uses its namespace `com.example.game_2048` as the store example in the name rule
tests ([`userland/kernel_proofs/src/name_rule/local_tests.rs:24`](../kernel_proofs/src/name_rule/local_tests.rs#L24 "com.example.game_2048")).

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x1819`, with no comment in `Capsule.mk`
([`userland/capsule_game_2048/Capsule.mk:9`](Capsule.mk#L9 "CAPSULE_REQUIRED_CAPS")). Decoded
against the kernel table: CoreExec to run, IPC for the window services, Memory for the heap, and
GraphicsDisplayQuery and GraphicsSurfaceCreate for its window surface
([`src/capabilities/types/defs.rs:20-32`](../../src/capabilities/types/defs.rs#L20-L32 "GraphicsSurfaceCreate")).
No FileSystem, Network or Debug bit. Service `service:4920:com.example.game_2048`, reply
`reply:4921:endpoint.com.example.game_2048.reply`; the domain is `com.example`
([`userland/capsule_game_2048/Capsule.mk:3-8`](Capsule.mk#L3-L8 "com.example")).

All state is the board and a game-over flag in memory
([`userland/capsule_game_2048/src/game/app.rs:21-24`](src/game/app.rs#L21-L24 "over")): there is
no high score file, and closing the window loses the game.

## Build and image

| Item | Value | Source |
|---|---|---|
| Make include | the top-level build reads its `Capsule.mk` | [`mk/20-build.mk:753`](../../mk/20-build.mk#L753 "capsule_game_2048") |
| Build target | `make nonos-mk-game_2048`; `-sign` for certificate, manifest and trailer | [`nonos-mk/capsule.mk:254`](../../nonos-mk/capsule.mk#L254 "nonos-mk-$(1)"), [`nonos-mk/capsule.mk:363`](../../nonos-mk/capsule.mk#L363 "nonos-mk-$(1)-sign") |
| Release profile | abort on panic, `opt-level = 2`, no LTO, stripped | [`userland/capsule_game_2048/Cargo.toml:24-29`](Cargo.toml#L24-L29 "profile.release") |
| Store | `/capsules/game_2048.*` in `NONOS_STORE_DEMO_ENTRIES`, packed into the QEMU block store by `$(QEMU_BLK_STORE_STAMP)` | [`mk/40-boot-disk.mk:86-89`](../../mk/40-boot-disk.mk#L86-L89 "game_2048"), [`mk/40-boot-disk.mk:189-190`](../../mk/40-boot-disk.mk#L189-L190 "QEMU_BLK_STORE_STAMP") |

## Limits

- `tools-2048` keeps the score as `u64`
  ([`userland/upstream-src/tools-2048/src/core.rs:166`](../upstream-src/tools-2048/src/core.rs#L166 "score")),
  and `paint` casts it to `u32` before drawing
  ([`userland/capsule_game_2048/src/game/paint.rs:67`](src/game/paint.rs#L67 "as u32")), so a
  score past `u32::MAX` would wrap on screen.

The app model it is built on is described in
[Applications, window manager and desktop shell](../../docs/userland/writing-an-app.md).
