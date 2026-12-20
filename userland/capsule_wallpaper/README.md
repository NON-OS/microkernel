# capsule_wallpaper

## Role

`capsule_wallpaper` paints the desktop background. it registers one
full-screen surface, submits it to the compositor at `z` 0, below the desktop
shell overlay and every application window, and keeps it painted with the
wallpaper the policy store names. the chosen images come from the wallpaper
catalog over IPC; a built-in picture is linked in so the background is up
before any fetch returns. the page is
[System apps and services](../../docs/using/apps.md).

```text
policy (Field::Wallpaper) --> wallpaper --> wallpaper catalog (JPEG bytes)
                                  |
                                  | decode, stretch, paint into the backing
                                  v
                    own surface at z 0 --> compositor (OP_SCENE_SUBMIT)
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

the capsule paints one full-screen background and nothing else: no second
surface, no input, no window management, and no writing of the chosen wallpaper
(that is that of the policy store). it reads no files and keeps no history of past
wallpapers. it decodes JPEG, PNG, BMP and raw LZ4 only, into a fixed maximum
buffer, and does no scaling beyond the stretch to the surface.
