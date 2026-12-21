# capsule_wayland_proofs

The Wayland server of the Linux personality, `userland/capsule_linux/src/linux/wayland/`, the whole of it, compiled on the host through `#[path]` at the path it has in the capsule, `crate::linux::wayland` [`userland/capsule_wayland_proofs/src/linux/mod.rs:72`](src/linux/mod.rs#L72 "capsule_linux/src/linux/wayland/mod.rs"), [`userland/capsule_wayland_proofs/src/lib.rs:17`](src/lib.rs#L17 "//! The Wayland server of the Linux personality"). Nothing in it is copied or changed: every request is decoded, dispatched and answered by the shipped files. The connection queues and the size rule are shipped files too [`userland/capsule_wayland_proofs/src/linux/mod.rs:53`](src/linux/mod.rs#L53 "capsule_linux/src/linux/unix/conn.rs"), [`userland/capsule_wayland_proofs/src/linux/mod.rs:69`](src/linux/mod.rs#L69 "capsule_linux/src/linux/whole.rs"). The package is `nonos_capsule_wayland_proofs` [`userland/capsule_wayland_proofs/Cargo.toml:10`](Cargo.toml#L10 "name = ").

## Host doubles

What the server reaches outside itself is a host double, bound under the crate names the capsule uses [`userland/capsule_wayland_proofs/Cargo.toml:25-26`](Cargo.toml#L25-L26 "nonos_libc = "):

| Double | Stands in for | What it does |
|---|---|---|
| `libc_shim/` | `nonos_libc` | answers the kernel calls of the server on the host and keeps per thread what the server said, registered and was sent [`userland/capsule_wayland_proofs/libc_shim/src/lib.rs:17-19`](libc_shim/src/lib.rs#L17-L19 "//! The calls the Wayland server makes") |
| `skeleton_shim/` | `nonos_app_skeleton` | one desktop per thread (display, window manager, compositor, clipboard) that keeps every call, with the shipped pure parts mounted; see [skeleton_shim/README.md](skeleton_shim/README.md) |
| `src/linux/` | the rest of the personality | the guest, descriptors and memory, clocks and pipes, the console [`userland/capsule_wayland_proofs/src/linux/mod.rs:17-19`](src/linux/mod.rs#L17-L19 "//! The personality around the Wayland server") |

A session is one client: request bytes and descriptors in, served, input pumped, events and descriptors out, as the `sendmsg`, `recvmsg` and serve loop of the capsule drive it [`userland/capsule_wayland_proofs/src/session.rs:17-20`](src/session.rs#L17-L20 "//! One client's connection"). Input arrives as an NINP frame from the pid of the router [`userland/capsule_wayland_proofs/src/input.rs:17`](src/input.rs#L17 "//! Input as the router delivers it"). `src/client.rs` is a hand-written client that builds requests word by word [`userland/capsule_wayland_proofs/src/client.rs:17`](src/client.rs#L17 "//! A client written by hand").

## The host server

`nonos-wayland-host <socket> [control-socket]` serves real clients (foot, GTK, Qt) on a Unix socket, one guest each [`userland/capsule_wayland_proofs/src/bin/host.rs:17-20`](src/bin/host.rs#L17-L20 "//! nonos-wayland-host: the personality")], built from `src/bin/host.rs` [`userland/capsule_wayland_proofs/Cargo.toml:21`](Cargo.toml#L21 "nonos-wayland-host"). The control socket takes one command a line [`userland/capsule_wayland_proofs/src/host/control.rs:88-127`](src/host/control.rs#L88-L127 "input::tap"):

| Command | Effect |
|---|---|
| `type`, `key`, `motion`, `click`, `press`, `release`, `wheel` | input routed to the server |
| `display` | the size of the display |
| `dump <path>` | the window pixels as a PPM (`P6`) [`userland/capsule_wayland_proofs/src/host/dump.rs:55`](src/host/dump.rs#L55 "P6") |
| `focus`, `clip-set`, `clip`, `state` | keyboard focus, the clipboard, the scene said line by line |

`NONOS_WAYLAND_DISPLAY=<w>x<h>` sets the display size from the start and `NONOS_WAYLAND_CLIPBOARD=1` gives the desk a clipboard service [`userland/capsule_wayland_proofs/src/bin/host.rs:24-26`](src/bin/host.rs#L24-L26 "NONOS_WAYLAND_DISPLAY"). With `NONOS_WAYLAND_RECORD=<path>` each client session is recorded to a numbered file [`userland/capsule_wayland_proofs/src/host/client.rs:130`](src/host/client.rs#L130 "std::env::var"): the bytes of each read with the length of each descriptor it carried (`R`) and each frame put in the inbox from outside (`I`), each with the server clock [`userland/capsule_wayland_proofs/src/record.rs:17-22`](src/record.rs#L17-L22 "//! A client's session as a file").

## Tests

| Area | Files |
|---|---|
| Replay of real clients | `tests/replay.rs` plays the six records in `tests/sessions/` (foot, KeePassXC, pcmanfm, LibreOffice, Firefox) into a fresh server; each is served whole with no request unserved and no protocol error, and what the desktop was asked is held to what the session did live [`userland/capsule_wayland_proofs/tests/replay.rs:17-20`](tests/replay.rs#L17-L20 "//! Recorded sessions"). A descriptor in a record is played back as a zeroed memfd of its length. |
| Protocol hostility | `fuzz.rs`, requests a client should never send [`userland/capsule_wayland_proofs/tests/fuzz.rs:17`](tests/fuzz.rs#L17 "//!"); `fuzz_protocol.rs`, seeded runs of real requests [`userland/capsule_wayland_proofs/tests/fuzz_protocol.rs:17`](tests/fuzz_protocol.rs#L17 "//!"); `new_id.rs`, `new_id_server.rs`, a new id naming a live object or the server range ends the client [`userland/capsule_wayland_proofs/tests/new_id.rs:18`](tests/new_id.rs#L18 "//!"), [`userland/capsule_wayland_proofs/tests/new_id_server.rs:17`](tests/new_id_server.rs#L17 "//!") |
| xdg-shell | `xdg_first.rs`, `xdg_roles.rs`, `xdg_v6.rs`, `xdg_output.rs`: configure order, roles refused with their protocol error, versions 3 to 6, output details [`userland/capsule_wayland_proofs/tests/xdg_roles.rs:18`](tests/xdg_roles.rs#L18 "//!") |
| Windows | `windows.rs`, `windows_bound.rs` (at most 32 windows a client, [`userland/capsule_linux/src/linux/wayland/window_front/front.rs:40`](../capsule_linux/src/linux/wayland/window_front/front.rs#L40 "pub const MOST_WINDOWS")), `edge_resize.rs`, `max_restore.rs`, `minimize_lit.rs`, `own_frame_edges.rs`, `self_decorated.rs`, `hover_bar.rs`, `seatless_frame.rs` |
| Popups | `popup_geometry.rs`, `popup_key_grab.rs`, `popup_still_pointer.rs`, `popup_unmap.rs`, `popup_window.rs` |
| Surfaces and pixels | `damage_reads.rs`, `damage_read_fails.rs`, `damage_apart.rs`, `pixels_mapped.rs`, `swapchain.rs`, `pinned.rs`, `pinned_counted.rs`, `pinned_geometry.rs`, `opaque_region.rs`, `geometry_crop.rs`, `geometry_viewport.rs` |
| Subsurfaces and pools | `empty_subsurface.rs`, `subsurface_bounds.rs`, `subsurface_skew.rs`, `pool_kept_id.rs`, `pool_reuse.rs` |
| Seat, data and time | `seat.rs`, `cursor.rs`, `desk_clipboard.rs`, `dnd.rs`, `presentation.rs`, `refresh.rs` |

The cargo-fuzz target `wayland_session` feeds any bytes as one client session: every global bound, then requests, raw wire bytes, shm descriptors or desktop input; the server must not panic, must answer with whole events and must keep what it holds bounded [`userland/capsule_wayland_proofs/fuzz/fuzz_targets/wayland_session.rs:17-22`](fuzz/fuzz_targets/wayland_session.rs#L17-L22 "//! Any bytes as one Wayland client"). It is listed under `ci` in [`fuzz/targets.json:480`](../../fuzz/targets.json#L480 "userland/capsule_wayland_proofs"); see [fuzz/README.md](fuzz/README.md).

`examples/` times the bridge on the host: a frame per commit ([`userland/capsule_wayland_proofs/examples/bridge_bench.rs:17`](examples/bridge_bench.rs#L17 "//! What a guest's frame costs")), input ([`userland/capsule_wayland_proofs/examples/input_bench.rs:17`](examples/input_bench.rs#L17 "//! What input on a Linux window costs")), input latency ([`userland/capsule_wayland_proofs/examples/input_latency.rs:17`](examples/input_latency.rs#L17 "//! How long the Wayland bridge holds")) and the first frame ([`userland/capsule_wayland_proofs/examples/startup_bench.rs:17`](examples/startup_bench.rs#L17 "//! What a Linux app's first frame costs")). They print timings; no check runs them.

## Run it

```sh
cd userland/capsule_wayland_proofs && cargo test --release
nix build .#checks.x86_64-linux.proofs-capsule_wayland_proofs -L
```

The toolchain is the nightly the root `rust-toolchain.toml` pins [`rust-toolchain.toml:2`](../../rust-toolchain.toml#L2 "channel"). `nix flake check` runs it as `proofs-capsule_wayland_proofs`: every `userland/*_proofs` crate with a `Cargo.lock` is a proof lane [`tools/nix/checks.nix:22-24`](../../tools/nix/checks.nix#L22-L24 "proofDirs ="), running `cargo test --release` with overflow checks on [`tools/nix/checks.nix:149`](../../tools/nix/checks.nix#L149 "cargo test --frozen --release --config") and clippy with `-D warnings` over all targets [`tools/nix/checks.nix:110`](../../tools/nix/checks.nix#L110 "cargo clippy --frozen --release --all-targets"). The crate runs Linux system calls on the host, so the lane exists only on x86_64 Linux [`tools/nix/checks.nix:37`](../../tools/nix/checks.nix#L37 "userland/capsule_wayland_proofs"), [`tools/nix/checks.nix:176`](../../tools/nix/checks.nix#L176 "needsX86Linux))) proofDirs").
