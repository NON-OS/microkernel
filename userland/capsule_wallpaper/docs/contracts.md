# capsule_wallpaper: contracts, authority and privacy

What `capsule_wallpaper` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_wallpaper](../README.md).

## Microkernel contract

- `MkServiceLookup` (`mk_service_lookup`) finds the `compositor`, the `policy`
  store, the catalog and the trusted setters.
- `MkMmap` and `MkMunmap` (`mk_mmap`, `mk_munmap`) allocate the backing, and
  `MkSurfaceRegister` and `MkSurfaceShare` (`mk_surface_register`,
  `mk_surface_share`) turn it into a surface the compositor can map, sized from
  the compositor `OP_DISPLAY_INFO`.
- `MkIpcCall` (`mk_ipc_call_timeout`) submits the scene and commits damage to
  the compositor, asks `policy` for `Wallpaper` and fetches catalog images in
  chunks.
- `MkIpcRecvFrom` and `MkIpcReply` (`mk_ipc_recv_from`, `mk_ipc_reply`) serve
  `service:4340:wallpaper`. `MkDisplayVsyncWait` (`mk_display_vsync_wait`) is
  the idle clock and the fade clock; `MkYield` gives up the slice when there is
  no frame to draw.
- the kernel mirror is `src/userspace/capsule_wallpaper`, under the feature
  `nonos-capsule-wallpaper`.

## Interface contract

requests use a 20-byte header with magic `0x4E57_4C50` ("NWLP"), version 1:

| op | value | purpose |
|---|---|---|
| `OP_HEALTHCHECK` | `0x0001` | liveness ping, empty body |
| `OP_SET_WALLPAPER` | `0x0002` | paint a colour or an image carried in the request (PNG, BMP, JPEG or raw LZ4) |
| `OP_GET_WALLPAPER` | `0x0003` | the current colour, placement policy, size and alpha |
| `OP_SET_POLICY` | `0x0004` | the placement: `Fill`, `Fit`, `Stretch`, `Center` or `Tile` |
| `OP_FADE` | `0x0005` | fade to a target alpha over a duration |

`OP_SET_WALLPAPER` is accepted only from the pids behind `desktop_shell` and
`policy`, looked up with `MkServiceLookup` on every request; any other sender
gets `E_ACCES` (`-13`). a frame whose header is refused is answered with
`E_BAD_MAGIC` (`-71`), `E_BAD_VERSION` (`-93`) or `E_BAD_LEN` (`-90`); an
unknown op with an empty body gets `E_BAD_OP` (`-38`).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x1818`: IPC (`0x08`), Memory (`0x10`),
GraphicsDisplayQuery (`0x800`) and GraphicsSurfaceCreate (`0x1000`).
GraphicsDisplayQuery is the bit `MkDisplayVsyncWait` needs; GraphicsSurfaceCreate
covers the mmap, register and share of the backing. there is no FileSystem
(images come from the catalog over IPC), and no Debug, network, driver or
admin authority. the kernel installs the mask from the verified manifest and
the capsule cannot widen it.

## Privacy and persistence

the capsule reads no user files and stores nothing. the chosen wallpaper is the
policy store `Wallpaper` field, which is kept across reboots only as one of
the answers first-boot setup keeps on a persistent install. the capsule itself
holds only the current surface and the decoded image in its heap.
