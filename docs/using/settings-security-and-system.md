# Settings: the Security, Appearance, Privacy, Sound, Updates and Developer panels

What each of the last six panels of [Settings](settings.md) holds.

## Security

| Row | What it shows |
|---|---|
| `Machine key` | Asked of the TPM each time the panel opens. Saved Wi-Fi passphrases are sealed with it. |

The panel also notes that SMEP, SMAP, UMIP, NX and WP are set at boot when the CPU has them. Nothing here can switch them off. See [Protections and limits](../security/protections-and-limits.md).

## Appearance

| Row | What it changes |
|---|---|
| `Wallpaper` | The desktop wallpaper. |
| `Wallpapers kept` and the list under it | Which wallpapers are read from the disk at all. The wallpaper of the desktop itself is always kept. |
| `Pointer speed` | How far the pointer moves. It scales mouse movement only. |

Four wallpapers ship, by the NØNOS team: `Canyon neon`, the default, then `Canyon real`, `Canyon real soft` and `Neon sign` (`nonos-data/wallpapers/catalog.txt`, `userland/policy_proto/src/wallpaper_labels.rs`). Each is served only if its bytes match its SHA-256 pin (`userland/nonos_wallpapers/src/pins.rs`). The 62 wallpapers of 0.9.2 and earlier stay in the source tree and are not in the build.

A wallpaper picked in 0.9.2 or earlier was kept by its place in the old list of 63, and that place now names another picture or none. So after an update, a kept choice reads as `Canyon neon` with all four kept, and everything else kept with it, such as the name, keyboard and network, is restored as it was. Pick again in `Wallpaper` to change it. The setup record says this with its version, 7 (`userland/policy_proto/src/setup_record/era.rs`); the settings record says it with an entry naming the era of the list (`userland/policy_proto/src/settings_record/era.rs`).

## Privacy

| Row | What it shows |
|---|---|
| `Keep data across reboots` | Whether this machine keeps data. Read only: the Mode step of setup turns it on with `Install to this computer`, a disk NONOS was installed to has it on at every boot, and without it nothing is written to disk. |

The note under the row says `Files and installed apps are kept between boots`. Only part of that holds. A Qwen model installed from the store is kept, but a Linux package is held in memory until restart, and files you make in Files or Editor are not kept. What is kept when the field is on, and what is not even then, is on [Files](files-persistence.md#what-is-kept-after-power-off).

## Sound

| Row | What it changes or shows |
|---|---|
| `Output device` | What the sound hardware reported when the panel opened, for example `Speakers and headphone jack` or `Headphones`, or the reason nothing plays. |
| `System sound` | The tones of the desktop itself, on or off. |
| `Volume` | How loud the desktop tones are. |
| `Alert sounds` | A tone for warnings and errors. |

`Volume` here is the tones' level only. The master volume, which every sound passes through, is set with the volume keys or the slider in Music. The notes under `System sound` and `Volume` still say Music has its own volume; in this release The Music slider is the master volume. See [Sound and media](audio.md).

## Updates

| Row | What it shows |
|---|---|
| `Version`, `Commit`, `Toolchain`, `Architecture` | What was recorded when this image was built. |

The panel shows no "signed" badge: Settings cannot check the image signature itself, so it does not claim one. To install a newer image, see [Update](../install/update.md).

## Developer

| Row | What it changes |
|---|---|
| `Preemptive scheduling` | Whether the timer ends the turn of a program, so none can hold the processor. The policy store passes the change to the kernel. |
