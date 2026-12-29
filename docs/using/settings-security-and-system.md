# Settings: the Security, Appearance, Accessibility, Privacy, Sound, Updates and Developer panels

What each of the last seven panels of [Settings](settings.md) holds.

## Security

| Row | What it shows |
|---|---|
| `Passphrase` | The lock screen passphrase, typed in the prompt of the system, never in this window; only a slow hash of it is kept, and a forgotten one cannot be recovered ([`security.rs:23-29`](../../userland/capsule_settings/src/settings/schema/blocks/security.rs#L23-L29 "note")). |
| `Auto-lock after idle (min)`, `Lock when the lid closes`, `A playing video holds back auto-lock` | When the screen locks by itself; `Lock when the lid closes` needs a lock passphrase, and closing the lid never stops the computer ([`field_label.rs:67-68`](../../userland/policy_proto/src/field_label.rs#L67-L68 "LockOnLid")). |
| `Machine key` | Asked of the TPM each time the panel opens. Saved Wi-Fi passphrases are sealed with it ([`security.rs:38-43`](../../userland/capsule_settings/src/settings/schema/blocks/security.rs#L38-L43 "Machine")). |
| `Ask about installed software at the next start` | Whether programs you install run here is chosen in setup alone. Press Enter and setup puts that one question, `Installed software`, again at the next start, once the disk is unlocked; the row then says `Setup asks at the next start`. Nothing changes until you answer there: choose `Also software installed here` to let them run. Leaving the question or choosing `Only NØNOS software` keeps what this computer runs today. A computer that already runs installed software is not asked ([`mark.rs:38-45`](../../userland/capsule_setup_wizard/src/consent/mark.rs#L38-L45 "Marked")). |

The panel also notes that SMEP, SMAP, UMIP, NX and WP are set at boot when the CPU has them. Nothing here can switch them off: that block has no rows ([`security.rs:59-62`](../../userland/capsule_settings/src/settings/schema/blocks/security.rs#L59-L62 "Kernel")). See [Protections and limits](../security/protections-and-limits.md).

## Appearance

| Row | What it changes |
|---|---|
| `Color theme`, `High contrast mode`, `UI animations`, `Text size` | How every app draws; every app follows a change within about a second ([`appearance.rs:24-31`](../../userland/capsule_settings/src/settings/schema/blocks/appearance.rs#L24-L31 "Theme")). |
| `Wallpaper` | The desktop wallpaper ([`appearance.rs:34`](../../userland/capsule_settings/src/settings/schema/blocks/appearance.rs#L34 "Wallpaper")). |
| `Wallpapers kept` and the list under it | Which wallpapers are read from the disk at all. The wallpaper of the desktop itself is always kept. |
| `Pointer speed` | How far the pointer moves. It scales mouse movement only ([`appearance.rs:45`](../../userland/capsule_settings/src/settings/schema/blocks/appearance.rs#L45 "MouseSensitivity")). |
| `Arrangement`, `Display`, `Scale`, `Brightness` | The displays: Extended waits for a second display, each display has its own scale, and brightness follows the brightness keys, and the row shows the level the keys moved a tick later with the page left open ([`page_tick.rs:92`](../../userland/capsule_settings/src/settings/page_tick.rs#L92 "Appearance")), and is not kept: each start begins at the level the firmware sets ([`appearance.rs:48-49`](../../userland/capsule_settings/src/settings/schema/blocks/appearance.rs#L48-L49 "Displays"), [`access_knob.rs:57-60`](../../userland/capsule_settings/src/settings/schema/access_knob.rs#L57-L60 "Arrange")). |
| `Graphics` | Whether a graphics card draws the desktop. With none, on the firmware's framebuffer or the plain framebuffer driver, it says `None: the processor draws every frame, so a large screen or scale is slower` ([`text.rs:27-28`](../../userland/capsule_settings/src/settings/screens/text.rs#L27-L28 "NO_GPU"), [`plain.rs:28`](../../userland/compositor/src/display/plain.rs#L28 "plain_rule")). Shown, never set. |

19 wallpapers ship, by the NØNOS team. `Chip` is the default, and the list shows every name ([`nonos-data/wallpapers/catalog.txt:14-32`](../../nonos-data/wallpapers/catalog.txt#L14-L32 "nonos"), [`userland/policy_proto/src/wallpaper_labels.rs:23-24`](../../userland/policy_proto/src/wallpaper_labels.rs#L23-L24 "WALLPAPER_LABELS")). Each is served only if its bytes match its SHA-256 pin ([`userland/nonos_wallpapers/src/pins.rs:23`](../../userland/nonos_wallpapers/src/pins.rs#L23 "PINS")). The 62 wallpapers of 0.9.2 and earlier stay in the source tree and are not in the build.

A wallpaper picked in 0.9.2 or earlier was kept by its place in the old list of 63, and that place now names another picture or none. So after an update, a kept choice reads as `Chip` with all 19 kept, and everything else kept with it, such as the name, keyboard and network, is restored as it was. Pick again in `Wallpaper` to change it. The setup record says this with its version, 7 ([`userland/policy_proto/src/setup_record/era.rs:33`](../../userland/policy_proto/src/setup_record/era.rs#L33 "version")); the settings record says it with an entry naming the era of the list ([`userland/policy_proto/src/settings_record/era.rs:38`](../../userland/policy_proto/src/settings_record/era.rs#L38 "ENTRY")). A choice made in 0.9.3 stays as it was: the four wallpapers of 0.9.3 keep their places, and the later ones are off until turned on in the list.

## Accessibility

Each display has its own values ([`accessibility.rs:20`](../../userland/capsule_settings/src/settings/schema/blocks/accessibility.rs#L20 "ACCESSIBILITY")).

| Row | What it changes |
|---|---|
| `Display` | Which display the other rows are for. |
| `Colour filter` | Greyscale, or a shift of the colours for red-weak, green-weak or blue-weak sight. |
| `High contrast` | More contrast in everything the display shows, whatever program drew it. |
| `Magnification` | 1.5 to 8 times, over the whole display. |
| `Magnifier follows` | The pointer, or the focused window. On the lock screen it goes to the middle of the display, where the passphrase is typed ([`magnifier_rule.rs:35`](../../userland/compositor/src/display/magnifier_rule.rs#L35 "follows")). |

Where data is kept, the desktop puts these values back before it draws its first frame, so they are on the first lock screen too ([`display_replay.rs:56`](../../userland/capsule_desktop_shell/src/server/display_replay.rs#L56 "at_start")). It waits for them up to 1.5 seconds ([`display_start.rs:22`](../../userland/capsule_desktop_shell/src/state/display_start.rs#L22 "WAIT_MS")). From a slower disk they arrive while the lock screen is already up. When a change could not be kept, the status strip says so ([`page.rs:50`](../../userland/capsule_settings/src/settings/access/page.rs#L50 "not kept")).

## Privacy

| Row | What it shows |
|---|---|
| `Keep data across reboots` | Whether this machine keeps data. Read only: the Mode step of setup turns it on with `Install to this computer`, a disk NONOS was installed to has it on at every boot, and without it nothing is written to disk ([`read_only.rs:29`](../../userland/capsule_settings/src/settings/schema/read_only.rs#L29 "Persistent")). |
| `Sent since boot` | Every destination this machine has sent to, counted as each frame leaves, held in memory only ([`privacy.rs:27-30`](../../userland/capsule_settings/src/settings/schema/blocks/privacy.rs#L27-L30 "Sent")). Each row first says what the destination is, such as `This network's router`, `Asking this network for an address`, `The Nym directory` or `A machine outside this network`, judged from the address, the port and the lease alone ([`sent_what.rs:32`](../../userland/capsule_settings/src/settings/ui/sent_what.rs#L32 "what")). |

The note under the row says `Chosen once, during setup. Without it, nothing is written to disk.` ([`privacy.rs:23`](../../userland/capsule_settings/src/settings/schema/blocks/privacy.rs#L23 "Chosen")). Even with it on, not everything is kept. A Qwen model installed from the store is kept, but a Linux package is held in memory until restart, and files you make in Files or Editor are not kept. What is kept when the field is on, and what is not even then, is on [Files](files-persistence.md#what-is-kept-after-power-off).

## Sound

| Row | What it changes or shows |
|---|---|
| `Output device` | What the sound hardware reported when the panel opened, for example `Speakers and headphone jack` or `Headphones`, or the reason nothing plays. ([`userland/capsule_settings/src/settings/state/audio_output.rs:74`](../../userland/capsule_settings/src/settings/state/audio_output.rs#L74 "Speakers")) |
| `System sound` | The tones of the desktop itself, on or off. ([`field_label.rs:23`](../../userland/policy_proto/src/field_label.rs#L23 "SoundEnabled")) |
| `Volume` | How loud the desktop tones are. ([`field_label.rs:50`](../../userland/policy_proto/src/field_label.rs#L50 "Volume")) |
| `Alert sounds` | A tone for warnings and errors. ([`field_label.rs:52`](../../userland/policy_proto/src/field_label.rs#L52 "AlertSounds")) |

`Volume` here is the level of the tones only. The master volume, which every sound passes through, is set with the volume keys or the slider in Music. The Sound panel has no notes under its rows ([`sound.rs:23-24`](../../userland/capsule_settings/src/settings/schema/blocks/sound.rs#L23-L24 "note")). See [Sound and media](audio.md).

## Updates

| Row | What it shows |
|---|---|
| `Version`, `Commit`, `Toolchain`, `Architecture` | What was recorded when this image was built ([`updates.rs:23-29`](../../userland/capsule_settings/src/settings/schema/blocks/updates.rs#L23-L29 "Recorded")). |

The panel shows no "signed" badge: Settings cannot check the image signature itself, so it does not claim one. To install a newer image, see [Update](../install/update.md).

## Developer

| Row | What it changes |
|---|---|
| `Preemptive scheduling` | Whether the timer ends the turn of a program, so none can hold the processor. The policy store passes the change to the kernel ([`developer.rs:25`](../../userland/capsule_settings/src/settings/schema/blocks/developer.rs#L25 "KernelPreempt")). |
