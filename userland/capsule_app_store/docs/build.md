# capsule_app_store: state, build and test

This page covers what the window keeps, how it is built and tested, and what
is not done yet.

## State and privacy

In memory only: the listings with the install progress of each one, the cursor, scroll, tab, search
text and the last answers from the market (`userland/capsule_app_store/src/store/state.rs`), and a proof once made, wiped when
dropped and never sent. It reads no files, writes nothing,
and has no FileSystem or Network bit; it does not see package bytes or URLs (the release URL is
skipped in `userland/capsule_app_store/src/store/market/release.rs`).

## Build and test

- `make nonos-mk-app_store` and `make nonos-mk-app_store-sign`.

`userland/model_fetch_proofs` mounts `userland/capsule_app_store/src/store/progress.rs` and `progress_text.rs` and checks
that every model reason reads as its own sentence. `userland/market_proofs` tests the market capsule
readiness gate that this window displays, and mounts the search, the order the market is asked
in, the progress words and buttons, and what Enter and `u` do (`userland/capsule_app_store/src/store/next_step.rs`).

## Not done yet

- Only `linux.` listings can be installed or opened (`userland/capsule_app_store/src/store/install.rs`), and Community
  listings built on this machine started or their key trusted; NONOS listings, and Community
  listings whose release the market did not return, answer "part of this system: start it from
  the dock", though no image has a dock (`userland/capsule_desktop_shell/Capsule.mk:33-40`).
- `build.rs` exports `ABOUT_GIT_SHA`, but nothing in `src/` reads it.
