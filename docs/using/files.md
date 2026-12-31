# Files

Where your files live on NONOS, how to work with them in Files, and exactly what is kept when the machine powers off.

## Parts

- [What is kept after power off, and the home of a Linux app](files-persistence.md)
- [Where this comes from](files-sources.md)

## The short version

- Every file you see lives in the [file store](../overview/glossary-dma-pool.md#file-store), `vfs_pool`, which holds it in memory ([`seed.rs:28`](../../userland/capsule_vfs/src/store/fdtable/seed.rs#L28 "seed")). At power off it is gone, unless it was written to the disk.
- NONOS forgets by default. The first mode setup offers is `Amnesic`, the default: RAM only, nothing written to any disk ([`mode.rs:20`](../../userland/capsule_setup_wizard/src/render/screens/mode.rs#L20 "Amnesic")). This is an [amnesic boot](../overview/glossary-amnesic-boot.md#amnesic-boot).
- Even on a system installed to a disk, Files and Editor do not write your files to the disk in this release. The Terminal command `keep` is the one way to keep a file you made ([`userland/capsule_terminal/src/command/builtin/nox/keep.rs:33`](../../userland/capsule_terminal/src/command/builtin/nox/keep.rs#L33 "persisted")). See [What is kept after power off](files-persistence.md#what-is-kept-after-power-off).

## What Files shows

Files (`app.file_manager`) browses the file store and nothing else ([`userland/capsule_file_manager/src/fm/sidebar_model.rs:78`](../../userland/capsule_file_manager/src/fm/sidebar_model.rs#L78 "Home")). Its sidebar has:

- Home, Recents and Tags. Recents lists the files you opened, from the file store access journal ([`journal.rs:43`](../../userland/capsule_vfs/src/store/fdtable/journal.rs#L43 "journal_list")).
- Favourites, the entries you pinned with `f` ([`event_actions.rs:39`](../../userland/capsule_file_manager/src/fm/event_actions.rs#L39 "toggle_favorite")).
- Places: Downloads (`/downloads/`), Root (`/`), Documents (`/docs/`) and Capsules (`/capsules/`) ([`userland/capsule_file_manager/src/fm/sidebar_model.rs:38`](../../userland/capsule_file_manager/src/fm/sidebar_model.rs#L38 "Root")). A fresh boot does not make `/downloads/` and no app saves into it, so Downloads shows an empty folder ([`userland/capsule_file_manager/src/fm/sidebar_model.rs:33`](../../userland/capsule_file_manager/src/fm/sidebar_model.rs#L33 "DOWNLOADS")). The Browser saves its downloads in `/home/Downloads` ([`userland/capsule_browser/src/browser/shell/save_vfs.rs:31`](../../userland/capsule_browser/src/browser/shell/save_vfs.rs#L31 "DIR")), and Music keeps its downloads in `/home/nonos/music` ([`name.rs:27`](../../userland/capsule_audio_player/src/fetch/name.rs#L27 "MUSIC_DIR")).
- At the foot, the drive card, labelled `NØNOS Drive` ([`sidebar_storage.rs:38`](../../userland/capsule_file_manager/src/fm/sidebar_storage.rs#L38 "DRIVE")). Its bar counts file slots in use, not bytes, because the store reports no byte ceiling to divide by ([`sidebar_usage.rs:27`](../../userland/capsule_file_manager/src/fm/sidebar_usage.rs#L27 "fill_pct")).

What a fresh boot holds:

| Path | What is there |
|---|---|
| `/home/nonos` | Your home folder. The desktop icons are its entries. It starts with `readme.txt`, `documents` and `workspace`. ([`seed.rs:40-47`](../../userland/capsule_vfs/src/store/fdtable/seed.rs#L40-L47 "workspace")) |
| `/home/nonos/music` | The Music library. Music creates it when it is missing. ([`name.rs:27`](../../userland/capsule_audio_player/src/fetch/name.rs#L27 "MUSIC_DIR")) |
| `/docs` | `about.txt` and `demo.txt`. ([`seed.rs:48-49`](../../userland/capsule_vfs/src/store/fdtable/seed.rs#L48-L49 "about")) |
| `/images` | Four sample pictures. ([`seed.rs:50-53`](../../userland/capsule_vfs/src/store/fdtable/seed.rs#L50-L53 "images")) |
| `/tmp` | Scratch space. ([`seed.rs:33`](../../userland/capsule_vfs/src/store/fdtable/seed.rs#L33 "tmp")) |
| `/capsules` | Signed programs from the disk store. Ordinary writes are refused there. ([`store_rules.rs:29`](../../userland/capsule_vfs/src/blk/store_rules.rs#L29 "CAPSULE_TREE")) |
| `/Movies` | The sample film, `test-pattern.avi`, on an image built with the media store (`store.media`). |

A USB stick cannot be opened in Files: on the development image Files says `USB drives can't be opened on this build yet` ([`words.rs:32`](../../userland/nonos_drives/src/words.rs#L32 "NOT_OPENABLE")), and a release image has no drive service. The file store reads one store, the one on the NONOS disk the machine booted from, and has no reader for other file systems ([`container.rs:17`](../../userland/nonos_disk_map/src/container.rs#L17 "store")).

## Opening a file

`Enter`, or a click, opens a folder in place and a file in the app that reads it ([`open_with_table.rs:42`](../../userland/capsule_file_manager/src/fm/open_with_table.rs#L42 "Extension")):

| Extension | Opens in |
|---|---|
| `txt`, `md`, `log`, `rs`, `toml`, `json`, `html` | Editor ([`open_with_table.rs:46-52`](../../userland/capsule_file_manager/src/fm/open_with_table.rs#L46-L52 "txt")) |
| `mp3`, `wav` | Music ([`open_with_table.rs:53-54`](../../userland/capsule_file_manager/src/fm/open_with_table.rs#L53-L54 "wav")) |
| `avi` | Video ([`open_with_table.rs:55`](../../userland/capsule_file_manager/src/fm/open_with_table.rs#L55 "avi")) |
| `png`, `jpg`, `jpeg`, `bmp`, `gif` | Image Viewer, which no image in this release carries; see [Image Viewer and Clock](apps.md#image-viewer-and-clock) ([`Cargo.toml:264`](../../Cargo.toml#L264 "image")) |

Any other file opens in the preview pane, as text or, for a binary file, as hex. So does a file whose app could not be started, and the status line says `that app could not be started; showing a preview` ([`event_open.rs:48`](../../userland/capsule_file_manager/src/fm/event_open.rs#L48 "preview")).

## Working with files

Files works with the mouse and with single keys. Press `?` for the key list; Space shows its next page when it has more than one, and any other key closes it ([`event_modes.rs:27`](../../userland/capsule_file_manager/src/fm/event_modes.rs#L27 "code")).

| Key | What it does |
|---|---|
| arrows, or `j`, `k`, `h`, `l` | Move, open, go up. ([`event_browse.rs:39`](../../userland/capsule_file_manager/src/fm/event_browse.rs#L39 "move_cursor")) |
| `Enter`, `l` | Open a folder, or preview a file. In the preview, `Up` and `Down` scroll and `Esc` goes back to the list ([`preview_key.rs:26`](../../userland/capsule_file_manager/src/fm/preview_key.rs#L26 "Browse")). |
| `Backspace`, `h` | Up one folder. ([`event_browse.rs:41`](../../userland/capsule_file_manager/src/fm/event_browse.rs#L41 "open_parent")) |
| `Space`, `a` | Check or uncheck an entry; select everything in view. |
| `n`, `m` | New file; new folder. ([`event_browse.rs:43-44`](../../userland/capsule_file_manager/src/fm/event_browse.rs#L43-L44 "NewFile")) |
| `r` | Rename. ([`event_browse.rs:45`](../../userland/capsule_file_manager/src/fm/event_browse.rs#L45 "Rename")) |
| `d` | Delete the selection or the entry under the cursor. Type `y` and `Enter` to confirm. ([`event_browse.rs:47`](../../userland/capsule_file_manager/src/fm/event_browse.rs#L47 "code")) |
| `c`, `x`, `p` | Copy, cut, paste into the current folder. ([`event_actions.rs:34-36`](../../userland/capsule_file_manager/src/fm/event_actions.rs#L34-L36 "yank")) |
| `o` | Duplicate. ([`event_actions.rs:37`](../../userland/capsule_file_manager/src/fm/event_actions.rs#L37 "duplicate")) |
| `u` | Switch read-only on or off. ([`event_actions.rs:38`](../../userland/capsule_file_manager/src/fm/event_actions.rs#L38 "readonly")) |
| `f` | Pin or unpin in Favourites. ([`event_actions.rs:39`](../../userland/capsule_file_manager/src/fm/event_actions.rs#L39 "favorite")) |
| `t` | Tag or untag. ([`event_browse.rs:46`](../../userland/capsule_file_manager/src/fm/event_browse.rs#L46 "Tag")) |
| `s` | Sort by name, size, date or type in turn. ([`event_actions.rs:42`](../../userland/capsule_file_manager/src/fm/event_actions.rs#L42 "code")) |
| `/` | Filter; type to search. ([`event_modes.rs:23`](../../userland/capsule_file_manager/src/fm/event_modes.rs#L23 "code")) |
| `Esc` | Close the window. While a large file is being copied, cancel the copy instead. ([`userland/capsule_file_manager/src/fm/app.rs:84`](../../userland/capsule_file_manager/src/fm/app.rs#L84 "KEY_ESC")) |

- Search finds files by name and by content. Content matching skips files over 1 MiB and binary files, which are still matched by name ([`search.rs:69`](../../userland/capsule_vfs/src/store/fdtable/search.rs#L69 "SEARCH_MAX_FILE_BYTES")).
- Results appear as they are found: the store is searched a page at a time, each page at most 256 files and 4 MiB of their text ([`search_page.rs:28-30`](../../userland/capsule_vfs/src/store/fdtable/search_page.rs#L28-L30 "PAGE_FILES")), and Esc stops a search under way, keeping the results found so far ([`event_query.rs:41`](../../userland/capsule_file_manager/src/fm/event_query.rs#L41 "stop_search")).
- The undo button of the header reverses a new file, new folder, rename, permission change, paste, move or duplicate, and says whether all, part or none of it was put back ([`userland/capsule_file_manager/src/fm/event_undo.rs:29`](../../userland/capsule_file_manager/src/fm/event_undo.rs#L29 "undo")).
- A copy of one file of 8 MiB or more is made a part at a time, and the footer says how far it has got, as in `Copying 1.2 GB of 4.0 GB` ([`copy_job.rs:48`](../../userland/capsule_file_manager/src/fm/copy_job.rs#L48 "LARGE"), [`copy_job.rs:151`](../../userland/capsule_file_manager/src/fm/copy_job.rs#L151 "words")). The window goes on answering while it runs.
- Before such a copy starts, Files checks the room left on the disk. If the file does not fit, it says `Not enough room for this copy: delete files to make room` and writes nothing ([`copy_job.rs:50`](../../userland/capsule_file_manager/src/fm/copy_job.rs#L50 "NO_ROOM")).
- `Esc`, or closing the window, cancels the copy. A disk that fills part way through also ends it, and so does a file that can no longer be read, as when its drive is pulled out: Files then says `The copy stopped: the file could no longer be read, so nothing was kept` ([`full_words.rs:45`](../../userland/capsule_file_manager/src/fm/full_words.rs#L45 "LOST")). Either way the part already written is removed, so no half copy is left, and the file copied is left as it was ([`copy_vfs.rs:47`](../../userland/capsule_file_manager/src/fm/copy_vfs.rs#L47 "remove")). A finished copy can be undone like any paste.
- Copying, moving or deleting on a drive that has been pulled out says `The drive was removed: nothing on it can be used until it is back`, makes nothing and changes nothing ([`full_words.rs:32`](../../userland/capsule_file_manager/src/fm/full_words.rs#L32 "GONE")). When only some of a paste can be done, the rest is done and Files says which kind of drive refused the others.
- A delete cannot be undone. There is no trash, so a delete also empties the undo list ([`prompt_run_op.rs:65`](../../userland/capsule_file_manager/src/fm/prompt_run_op.rs#L65 "trash")).
- A folder whose listing failed shows `Files are not available` with the reason, never an empty folder ([`listing_state.rs:29`](../../userland/capsule_file_manager/src/fm/listing_state.rs#L29 "available")).

## Limits of the file store

The file store refuses a write with "no room" (`ENOSPC`) past these limits, instead of failing as a whole ([`budget.rs:28`](../../userland/capsule_vfs/src/store/fdtable/budget.rs#L28 "ENOSPC")):

- 8192 names in all on the smallest machine, and one for every 32 KiB of the budget below on a larger one, at most 32768: 16384 at 2 GiB of memory, 32768 from 4 GiB ([`types.rs:22`](../../userland/capsule_vfs/src/store/fdtable/types.rs#L22 "MAX_FILES"), [`budget_size.rs:65-67`](../../userland/capsule_vfs/src/store/fdtable/budget_size.rs#L65-L67 "names_for")). One program may create at most a quarter of them, never fewer than 2048 ([`budget.rs:46-48`](../../userland/capsule_vfs/src/store/fdtable/budget.rs#L46-L48 "owner_share"), [`budget.rs:68-71`](../../userland/capsule_vfs/src/store/fdtable/budget.rs#L68-L71 "NAMES_PER_OWNER")).
- 256 MiB for one file ([`types.rs:28`](../../userland/capsule_vfs/src/store/fdtable/types.rs#L28 "MAX_FILE_BYTES")).
- A quarter of the machine memory for all programs' files together, at least 160 MiB and at most 4 GiB ([`userland/capsule_vfs/src/store/fdtable/budget_size.rs:57-58`](../../userland/capsule_vfs/src/store/fdtable/budget_size.rs#L57-L58 "for_ram"), [`budget_size.rs:32`](../../userland/capsule_vfs/src/store/fdtable/budget_size.rs#L32 "DATA_BYTES_CEIL")). The packages NØNOS itself staged at boot do not count against it ([`budget.rs:30-32`](../../userland/capsule_vfs/src/store/fdtable/budget.rs#L30-L32 "owner")).

## See also

- [The desktop](desktop.md)
- [Terminal](terminal.md)
- [Settings](settings.md)
- [Sound and media](audio.md)
- [Install to disk](../install/install-to-disk.md)
- [Boot modes](../install/boot-modes.md)
- [Device secrets and keys](../security/device-secrets-and-keys.md)
