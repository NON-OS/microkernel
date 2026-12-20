# Files

Where your files live on NONOS, how to work with them in Files, and exactly what is kept when the machine powers off.

## Parts

- [What is kept after power off, and the home of a Linux app](files-persistence.md)
- [Where this comes from](files-sources.md)

## The short version

- Every file you see lives in the [file store](../overview/glossary-dma-pool.md#file-store), `vfs_pool`, which holds it in memory. At power off it is gone, unless it was written to the disk.
- NONOS forgets by default. The first mode setup offers is `Amnesic (default)`: RAM only, nothing written to any disk. This is an [amnesic boot](../overview/glossary-amnesic-boot.md#amnesic-boot).
- Even on a system installed to a disk, Files and Editor do not write your files to the disk in this release. The Terminal command `keep` is the one way to keep a file you made. See [What is kept after power off](files-persistence.md#what-is-kept-after-power-off).

## What Files shows

Files (`app.file_manager`) browses the file store and nothing else. Its sidebar has:

- Home, Recents and Tags. Recents lists the files you opened, from the file store access journal.
- Favourites, the entries you pinned with `f`.
- Places: Downloads (`/downloads/`), Root (`/`), Documents (`/docs/`) and Capsules (`/capsules/`). A fresh boot does not make `/downloads/` and no app saves into it, so Downloads shows an empty folder. The Browser saves nothing, and Music keeps its downloads in `/home/nonos/music`.
- At the foot, the drive card, labelled `NØNOS Drive`. Its bar counts file slots in use, not bytes, because the store states no byte ceiling to divide by.

What a fresh boot holds:

| Path | What is there |
|---|---|
| `/home/nonos` | Your home folder. The desktop icons are its entries. It starts with `readme.txt`, `documents` and `workspace`. |
| `/home/nonos/music` | The Music library. Music creates it when it is missing. |
| `/docs` | `about.txt` and `demo.txt`. |
| `/images` | Four sample pictures. |
| `/tmp` | Scratch space. |
| `/capsules` | Signed programs from the disk store. Ordinary writes are refused there. |
| `/Movies` | Sample films, on an image built with them. |

A USB stick written by another system does not show up in Files. The file store reads one store, the one on the NONOS disk the machine booted from, and has no reader for other file systems.

## Opening a file

`Enter`, or a click, opens a folder in place and a file in the app that reads it:

| Extension | Opens in |
|---|---|
| `txt`, `md`, `log`, `rs`, `toml`, `json`, `html` | Editor |
| `mp3`, `wav` | Music |
| `avi` | Video |
| `png`, `jpg`, `jpeg`, `bmp`, `gif` | Image Viewer, which no image in this release carries; see [Image Viewer and Clock](apps.md#image-viewer-and-clock) |

Any other file opens in the preview pane, as text or, for a binary file, as hex. So does a file whose app could not be started, and the status line says `that app could not be started; showing a preview`.

## Working with files

Files works with the mouse and with single keys. Press `?` for the key list; any key closes it.

| Key | What it does |
|---|---|
| arrows, or `j`, `k`, `h`, `l` | Move, open, go up. |
| `Enter`, `l` | Open a folder, or preview a file. |
| `Backspace`, `h` | Up one folder. |
| `Space`, `a` | Check or uncheck an entry; select everything in view. |
| `n`, `m` | New file; new folder. |
| `r` | Rename. |
| `d` | Delete the selection or the entry under the cursor. Type `y` and `Enter` to confirm. |
| `c`, `x`, `p` | Copy, cut, paste into the current folder. |
| `o` | Duplicate. |
| `u` | Switch read-only on or off. |
| `f` | Pin or unpin in Favourites. |
| `t` | Tag or untag. |
| `s` | Sort by name, size, date or type in turn. |
| `/` | Filter; type to search. |
| `Esc` | Close the window. |

- Search finds files by name and by content. Content matching skips files over 1 MiB and binary files, which are still matched by name.
- The undo button of the header reverses a new file, new folder, rename, permission change, paste, move or duplicate, and says whether all, part or none of it was put back.
- A delete cannot be undone. There is no trash, so a delete also empties the undo list.
- A folder whose listing failed shows `Files are not available` with the reason, never an empty folder.

## Limits of the file store

The file store refuses a write with "no room" (`ENOSPC`) past these limits, instead of failing as a whole:

- 2048 names in all, and one program may create at most a quarter of them.
- 64 MiB for one file.
- An eighth of the machine memory for all programs' files together, at least 160 MiB and at most 512 MiB. The packages NØNOS itself staged at boot do not count against it.

## See also

- [The desktop](desktop.md)
- [Terminal](terminal.md)
- [Settings](settings.md)
- [Sound and media](audio.md)
- [Install to disk](../install/install-to-disk.md)
- [Boot modes](../install/boot-modes.md)
- [Device secrets and keys](../security/device-secrets-and-keys.md)
