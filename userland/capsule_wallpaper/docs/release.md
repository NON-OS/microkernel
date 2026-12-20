# capsule_wallpaper: the wire format, state, operating rules, release and verification

The wire format of `capsule_wallpaper`, the state it owns, its operating rules, and what a release must show; part of [capsule_wallpaper](../README.md).

## Wire format

magic `0x4E57_4C50`, version 1, a 20-byte little-endian header: magic `u32`,
version `u16`, op `u16`, flags `u16`, two pad bytes, `request_id` `u32`,
`payload_len` `u32`. a reply reuses the header, then a 4-byte `i32` status,
then the body.

`OP_SET_POLICY` is a 28-byte op on the wire: the 20-byte header followed by an
8-byte body of `policy` `u32` and a `u32` pad (`SET_POLICY_REQ_LEN` is 8). the
`policy` word is `Fill` 0, `Fit` 1, `Stretch` 2, `Center` 3 or `Tile` 4; any
other value is `E_INVAL`. `OP_SET_WALLPAPER` with an 8-byte body is a solid
colour (`argb` `u32`, `u32` pad); a longer body is decoded as an image.
`OP_FADE` takes 8 bytes (`target_alpha` `u32`, `duration_ms` `u32`).
`OP_GET_WALLPAPER` returns a 24-byte body (`argb`, `policy`, `width`,
`height`, `alpha`, pad). the scene submit the capsule sends the compositor
uses a separate protocol, magic `0x4E43_4D50` ("NCMP"), op `0x0002`, a 32-byte
body (`surface_handle` `u64`, `x`, `y`, `w`, `h`, `z`, pad), with `x` and `y`
0 and `z` `BOTTOM_Z` 0.

## State ownership

the capsule owns its backing (one mmap'd ARGB8888 buffer), the surface handle
the compositor maps, and the current `Context` (colour, alpha, placement
policy, the fade timeline and the subscriber plan). none of it is shared with
another process or persisted; the compositor maps the shared surface but the
the lifetime of the backing is that of the capsule.

## Operating rules

- the background surface is submitted at `z` 0, strictly below the shell
  overlay and application windows, so it never covers them.
- setup never maps a new backing on a retry: the registered surface keeps the
  first one, and only a fresh start (nothing yet names the backing) maps its
  own.
- only `desktop_shell` and `policy` may set the wallpaper image or colour; the
  placement and fade ops carry no image and are not gated on the setter list.
- the subscriber fetches a new image only when the policy index changed, and
  decodes into a bounded 1920 by 1080 buffer, so a hostile catalog cannot make
  it allocate without limit.

## Release target

0.9.2.

## Release evidence

`userland/wallpaper_catalog_proofs` covers the request path of the catalog on the
host, the subscriber job and plan, the backoff, and the built-in picture
paint (`first_paint_tests.rs`: ink, then the picture over the whole surface,
ink alone when it does not decode, nothing past a row). the worker thread and
the service loop are exercised at boot under the desktop image. build and sign with
`make nonos-mk-wallpaper` and `make nonos-mk-wallpaper-sign`.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x1818`.
- [ ] `OP_SET_WALLPAPER` refuses a sender that is not `desktop_shell` or
      `policy`.
- [ ] the surface comes up at `z` 0 with the built-in picture before any
      catalog fetch.
- [ ] a retry of setup reuses the registered backing rather than mapping a new
      one.

## Verification

[`src/protocol/header.rs`](../src/protocol/header.rs), [`src/protocol/ops.rs`](../src/protocol/ops.rs) and [`src/protocol/limits.rs`](../src/protocol/limits.rs)
fix the magic, ops and body lengths; [`src/server/handlers/set_policy.rs`](../src/server/handlers/set_policy.rs) fixes
the 28-byte `OP_SET_POLICY` decode and the `Policy` values; [`src/setup/prime/run.rs`](../src/setup/prime/run.rs)
fixes the setup path and [`src/first_paint/step.rs`](../src/first_paint/step.rs) the `z` 0 first submit; [`src/subscriber/tick.rs`](../src/subscriber/tick.rs)
fixes the 300-tick poll. every magic, op, length, errno and endpoint in [the parts of this README](../README.md#parts) is
set in those files, and `userland/wallpaper_catalog_proofs` exercises the
catalog side on the host.
