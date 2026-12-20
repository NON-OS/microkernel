# capsule_wallpaper: lifecycle, failures and the implemented surface

How `capsule_wallpaper` starts, serves and fails, and what it implements today; part of [capsule_wallpaper](../README.md).

## Runtime lifecycle

1. `_start` sets up the heap, then `wait_for_setup` retries `setup/prime` until
   the compositor answers and the surface is registered and submitted
   ([`src/setup/prime/run.rs`](../src/setup/prime/run.rs)).
2. `prime` discovers the compositor port, healthchecks it, allocates the
   backing, registers and shares the surface, and hands the backing to a
   worker thread ([`src/first_paint`](../src/first_paint)), which fills it with ink (`0xFF0A_0B0D`)
   and paints the linked-in picture
   (`nonos-data/wallpapers/nonos-canyon-neon.jpg`, the catalog default, in
   [`src/first_paint/embedded.rs`](../src/first_paint/embedded.rs)) over it. The service
   answers from then on: painting a whole screen took over a second under
   emulation, and the first call of the desktop shell went unanswered while setup
   did it. until the worker is done the service thread writes nothing to the
   backing and submits nothing; a request that paints waits for the worker.
   then the loop submits the scene. no worker, and setup paints it itself.
   it does not fetch the chosen wallpaper here; that would block setup for
   seconds, so the built-in picture goes up first.
3. the server loop serves requests, keeps the surface registered and committed,
   and runs the fade. every `POLL_EVERY` (300) subscriber ticks it asks the
   policy store for `Wallpaper`; when the index changed it fetches that image
   from the catalog, decodes it with the JPEG decoder of the toolkit into a buffer
   of at most 1920 by 1080 pixels, stretches it over the surface and commits
   damage.

## Failure model

- compositor not ready: setup is retried; the registered surface keeps naming
  the same backing so a busy compositor no longer sends setup back to the start
  and leaks a screen worth of memory each round.
- a scene submit or damage commit that times out is treated as a busy
  compositor, not a lost request (`CALL_REPLY_TIMEOUT_MS` 16, `BOOT` 250): the
  kernel queued it when the call was sent.
- catalog or policy unreachable: the current background stays.
- an image that does not decode leaves the background as it was and the request
  gets `E_INVAL` (`-22`).

## Current implemented surface

the five ops of the [interface contract](contracts.md#interface-contract), the surface setup and keep-registered path
([`src/server/scene`](../src/server/scene)), the policy subscriber that polls and fetches
([`src/subscriber`](../src/subscriber)), the catalog and policy clients, the JPEG decode and blit
([`src/paint`](../src/paint)), and the fade timeline. no second surface and no input handling.
