# capsule_wayland_proofs skeleton_shim

A host stand-in for `nonos_app_skeleton` under the files of the Wayland server, built under that crate name ([`Cargo.toml:15`](Cargo.toml#L15 "nonos_app_skeleton")). Its user is [`capsule_wayland_proofs`](../README.md) ([`../Cargo.toml:26`](../Cargo.toml#L26 "skeleton_shim")).

The desktop services (compositor, window manager, input router, clipboard) are one desktop per thread, kept in `desk.rs`, which a test or the host server reads back ([`src/lib.rs:20`](src/lib.rs#L20 "desk.rs")). The pure parts are the shipped files, mounted by path: the swapchain and its fence, the chrome rule, the inbox keys, the input decoder, and the popup placement of the window manager ([`src/lib.rs:28`](src/lib.rs#L28 "fence"), [`src/lib.rs:76`](src/lib.rs#L76 "positioner")).

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | the mounted shipping files and their crate paths |
| [`src/desk.rs`](src/desk.rs) | display, window manager, compositor, frame times, scene layers ([`desk.rs:199`](src/desk.rs#L199 "frame_time")) |
| [`src/desk_clip.rs`](src/desk_clip.rs) | one clipboard entry, its generation, and whether this process made it |
| [`src/desk_parts.rs`](src/desk_parts.rs) | present and layer-content ops told apart into boxes, as the compositor takes them |

It depends on the [`libc_shim`](../libc_shim/README.md) sibling for the inbox, and on the toolkit ([`Cargo.toml:20`](Cargo.toml#L20 "nonos_libc")).

## Limits

Nothing is composed or shown: the compositor counts what it is sent. A replace of a layer not held is refused, as in the compositor, but compositing itself is not modelled ([`src/desk.rs:224`](src/desk.rs#L224 "OP_SCENE_SUBMIT_LAYER")).
